//! Every page over the busiest places of the real databases, where a scene is fullest.

use std::path::PathBuf;
use std::time::Duration;

use sim_glass::{Faces, Knob, KnobRing, UnitInput};
use sim_glass_view::UnitView;
use sim_render::HeadlessGpu;
use sim3x::unit::{DisplayUnit, SCREEN_PX};
use sim3x_avionics::demo::Flier;
use sim3x_avionics::navdata::NavDb;
use sim3x_navdata::Sim3xNavDb;

const BUSY: [&str; 9] = [
    "KJFK", "KLAX", "KORD", "KATL", "KDFW", "KSFO", "KDCA", "KILG", "KPHX",
];
/// Pages the outer ring goes round.
const PAGES: usize = 11;
/// Steps from the closest range to the widest.
const RANGES: i32 = 30;

/// Bytes a scene may have here, three quarters of what a renderer takes.
const FULLEST: usize = 48 * 1_024;

struct Sweep {
    unit: DisplayUnit,
    view: UnitView,
    gpu: HeadlessGpu,
    db: Sim3xNavDb,
    flier: Flier,
    now: Duration,
    most_bytes: usize,
}

impl Sweep {
    fn turn(&mut self, ring: KnobRing, detents: i32) {
        let input = UnitInput::Turn {
            knob: Knob::Right,
            ring,
            detents,
        };
        let asked = self
            .unit
            .handle(&input, &self.flier.suite, &self.db, self.now);
        for command in asked {
            self.flier.send(command);
        }
    }

    /// Draws a frame as a display does, without the pictures beneath it.
    fn look(&mut self, of: &str) {
        self.now += Duration::from_millis(40);
        let frame = self
            .unit
            .draw(&self.flier.suite, &self.db, self.now)
            .unwrap();
        assert_eq!(self.unit.refused(), None, "{of}");
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let mut encoder = device.create_command_encoder(&Default::default());
        let encoded = self.view.encode(device, queue, &mut encoder, &frame, &[]);
        assert!(encoded.is_ok(), "{of}: {encoded:?}");
        queue.submit([encoder.finish()]);
        let wait = wgpu::PollType::wait_indefinitely();
        device.poll(wait).unwrap();
        let scenes = frame.sheets.iter().flat_map(|sheet| &sheet.scenes);
        let fullest = scenes.map(|slot| slot.scene.len()).max();
        self.most_bytes = self.most_bytes.max(fullest.unwrap_or_default());
    }
}

#[test]
#[ignore = "needs the compiled databases"]
fn every_page_can_be_drawn_over_the_busiest_places() {
    let list = std::env::var_os("SIM3X_NAVDATA_DIRS").unwrap();
    let folders: Vec<PathBuf> = std::env::split_paths(&list).collect();
    let gpu = pollster::block_on(HeadlessGpu::new()).unwrap();
    let faces = Faces::load().unwrap();
    let size = SCREEN_PX.map(|px| px * 2);
    let mut unit = DisplayUnit::new(faces);
    unit.pass_startup();
    let mut sweep = Sweep {
        unit,
        view: pollster::block_on(UnitView::new(&gpu.device, faces, size)).unwrap(),
        gpu,
        db: Sim3xNavDb::open(&folders),
        flier: Flier::touring(),
        now: Duration::from_secs(5),
        most_bytes: 0,
    };
    for ident in BUSY {
        let place = sweep.db.airport(ident).unwrap().point;
        sweep.most_bytes = 0;
        sweep.flier.at = place.at;
        sweep.flier.world.more = vec![place];
        sweep.flier.fly(3.0);
        sweep.turn(KnobRing::Outer, -(PAGES as i32));
        for page in 0..PAGES {
            sweep.turn(KnobRing::Inner, RANGES);
            for step in 0..=RANGES {
                sweep.look(&format!("{ident} page {page} range {step}"));
                sweep.turn(KnobRing::Inner, -1);
            }
            sweep.turn(KnobRing::Outer, 1);
        }
        assert!(sweep.most_bytes < FULLEST, "{ident}: {}", sweep.most_bytes);
    }
}

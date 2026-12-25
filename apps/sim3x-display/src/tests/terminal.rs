//! Pictures of real terminal charts, for a person to see that the pages, their places in
//! the archive and the aircraft on them agree.
//!
//! `SIM3X_NAVDATA_DIRS` lists the folders with the compiled data, separated as in `PATH`,
//! and `SIM3X_PICTURES` names the folder the pictures go to.

use std::path::PathBuf;
use std::time::Duration;

use sim_glass::{
    Chart, Faces, Knob, KnobRing, MapContent, MapView, TouchPhase, UnitFrame, UnitInput, pt,
};
use sim_glass_maps::{Charts, GlassMaps, MapSources};
use sim_glass_view::UnitView;
use sim_maplibre::{CockpitDeviceTier, HostGpu, HybridTileLoader, SharedMapRuntime};
use sim_render::HeadlessGpu;
use sim3x::unit::{DisplayUnit, SCREEN_PX};
use sim3x_avionics::demo::Flier;
use sim3x_avionics::navdata::NavDb;
use sim3x_avionics::suite::settings::ColourMode;
use sim3x_navdata::Sim3xNavDb;

/// Frames in which the tiles of a chart have to have come.
const FRAMES: usize = 600;

/// The page of waypoints is as many pages after the map.
const WAYPOINT_PAGE: i32 = 2;
/// Where the tabs and the buttons of a chart are touched.
const CHARTS_TAB: [f32; 2] = [1_242.0, 641.0];
const LIST: [f32; 2] = [950.0, 142.0];
/// The fifth chart of the list, an approach at each airport shown.
const FIFTH: [f32; 2] = [998.0, 412.0];
const EXPAND: [f32; 2] = [747.0, 681.0];

struct Display {
    unit: DisplayUnit,
    flier: Flier,
    db: Sim3xNavDb,
    now: Duration,
}

impl Display {
    fn draw(&mut self) -> UnitFrame {
        self.unit
            .draw(&self.flier.suite, &self.db, self.now)
            .unwrap()
    }

    fn touch(&mut self, [x, y]: [f32; 2]) -> UnitFrame {
        self.draw();
        for phase in [TouchPhase::Down, TouchPhase::Up] {
            let touch = UnitInput::Touch {
                finger: 0,
                phase,
                at: pt(x, y),
            };
            let asked = self
                .unit
                .handle(&touch, &self.flier.suite, &self.db, self.now);
            assert!(asked.is_empty(), "{asked:?}");
            self.now += Duration::from_millis(40);
        }
        self.draw()
    }
}

struct Pictures {
    gpu: HeadlessGpu,
    maps: GlassMaps,
    view: UnitView,
    folder: PathBuf,
}

impl Pictures {
    fn new(charts: Charts) -> Self {
        let gpu = pollster::block_on(HeadlessGpu::new()).unwrap();
        let host = HostGpu {
            instance: gpu.instance.clone(),
            adapter: gpu.adapter.clone(),
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
        };
        let loader = HybridTileLoader::new(None, None).into_shared_loader();
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let tier = CockpitDeviceTier::Desktop;
        let engine = SharedMapRuntime::new(host, tier, format, Some(loader)).unwrap();
        let sources = MapSources::real_world().with_charts(charts);
        let faces = Faces::load().unwrap();
        Self {
            maps: GlassMaps::new(engine, sources).unwrap(),
            view: pollster::block_on(UnitView::new(&gpu.device, faces, SCREEN_PX)).unwrap(),
            folder: std::env::var_os("SIM3X_PICTURES").unwrap().into(),
            gpu,
        }
    }

    fn save(&mut self, name: &str, frame: &UnitFrame) {
        let chart = |map: &MapView| matches!(map.content, MapContent::Chart(view) if view.chart == Chart::Terminal);
        assert!(frame.maps().any(chart), "{name}");
        let mut now = Duration::ZERO;
        for _ in 0..FRAMES {
            now += Duration::from_millis(16);
            self.maps.draw(now, frame, 1.0).unwrap();
            let wait = wgpu::PollType::wait_indefinitely();
            self.gpu.device.poll(wait).unwrap();
            if self.maps.settled() {
                break;
            }
        }
        let drawn = self.maps.pictures();
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let mut encoder = device.create_command_encoder(&Default::default());
        self.view
            .encode(device, queue, &mut encoder, frame, &drawn)
            .unwrap();
        queue.submit([encoder.finish()]);
        let rows =
            sim3x_panel::pixels_blocking((device, queue), self.view.screen(), SCREEN_PX).unwrap();
        let [width, height] = SCREEN_PX;
        let path = self.folder.join(name).with_extension("png");
        image::save_buffer(&path, &rows, width, height, image::ColorType::Rgba8).unwrap();
    }
}

#[test]
#[ignore = "draws compiled terminal charts for a person to look at"]
fn pictures_of_terminal_charts() {
    let list = std::env::var_os("SIM3X_NAVDATA_DIRS").unwrap();
    let folders: Vec<PathBuf> = std::env::split_paths(&list).collect();
    let db = Sim3xNavDb::open(&folders);
    let (charts, left_out) = Charts::of_files_blocking(db.chart_files());
    assert!(left_out.is_empty(), "{left_out:?}");
    let mut pictures = Pictures::new(charts);
    for ident in ["KTEB", "KEWR", "KATL"] {
        let airport = db.airport(ident).unwrap().point;
        let mut flier = Flier::at(0.0, 0.0, 30.0);
        flier.world.more.push(airport.clone());
        // Over the middle of the airport, where every chart has the airport's own sign, once
        // the avionics know it is the nearest.
        for seconds in [20.0, 0.1] {
            flier.at = airport.at;
            flier.fly(seconds);
        }
        let mut unit = DisplayUnit::new(Faces::load().unwrap());
        unit.pass_startup();
        let mut display = Display {
            unit,
            flier,
            db: db.clone(),
            now: Duration::from_secs(5),
        };
        let page = UnitInput::Turn {
            knob: Knob::Right,
            ring: KnobRing::Outer,
            detents: WAYPOINT_PAGE,
        };
        display.draw();
        let suite = &display.flier.suite;
        display.unit.handle(&page, suite, &display.db, display.now);
        let first = display.touch(CHARTS_TAB);
        pictures.save(&format!("{ident}-first"), &first);
        let list = display.touch(LIST);
        pictures.save(&format!("{ident}-list"), &list);
        let approach = display.touch(FIFTH);
        pictures.save(&format!("{ident}-chosen"), &approach);
        let expanded = display.touch(EXPAND);
        pictures.save(&format!("{ident}-expanded"), &expanded);
        display.flier.suite.settings.display.chart_colours = ColourMode::Night;
        let night = display.draw();
        pictures.save(&format!("{ident}-night"), &night);
    }
}

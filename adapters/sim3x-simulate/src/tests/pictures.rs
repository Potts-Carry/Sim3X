//! The panel of N642SP in flight, over the outside view and alone, on the real maps and the
//! navigation data of this disk.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use simulate_app::{Finger, FingerPhase};

use super::*;

/// The panel is shown in this window.
const WINDOW: [u32; 2] = [1_920, 1_200];
const FAST_CRUISE: ControlInputs = ControlInputs {
    throttle: 0.95,
    ..CRUISE
};
/// Tiles come over the network; the shots wait no longer than this for them.
const PATIENCE: Duration = Duration::from_secs(25);

fn shoot(bench: &mut Bench, frames: usize, file: &Path) {
    bench.draw_blocking(frames).unwrap();
    let shown = panel(bench).panel().expect("the panel is shown");
    assert_eq!(shown.failure(), None, "it was drawn");
    bench.save_picture_blocking(file).unwrap();
}

#[test]
#[ignore = "writes 1920x1200 shots of the panel in flight into $SIMULATE_VERIFY_OUT"]
fn render_the_panel_in_the_cockpit() {
    let folder = PathBuf::from(std::env::var_os("SIMULATE_VERIFY_OUT").unwrap());
    std::fs::create_dir_all(&folder).unwrap();
    // With the data of this disk, and nothing left behind on it.
    let mut options = Options::given([], |name| std::env::var_os(name)).unwrap();
    options.keeps = crate::Keeps::Nothing;
    options.link = None;
    options.volume = 0.0;
    let equipment = install(Equipment::default(), options);
    let bench = Bench::with_screen(equipment, WINDOW).unwrap();
    let mut bench = bench.expect("a graphics adapter");
    let hold = |bench: &mut Bench, seconds| bench.fly(seconds, FRAME_S, FAST_CRUISE).unwrap();
    hold(&mut bench, 1.0);
    fly_up_the_bay(deck_mut(&mut bench));
    hold(&mut bench, 5.0);
    let began = Instant::now();
    let below = folder.join("panel_1_below.png");
    shoot(&mut bench, 60, &below);
    while began.elapsed() < PATIENCE && !panel(&mut bench).panel().unwrap().settled() {
        shoot(&mut bench, 20, &below);
    }
    bench.next_panel_size();
    hold(&mut bench, 20.0);
    shoot(&mut bench, 60, &folder.join("panel_2_whole.png"));
    // The button beside the engine strip that opens the pages.
    let shown = panel(&mut bench).panel().unwrap();
    let at_px = shown.window_px_of([1_180.0, 740.0]);
    for phase in [FingerPhase::Down, FingerPhase::Up] {
        assert!(bench.touch(Finger {
            id: 1,
            phase,
            at_px
        }));
    }
    shoot(&mut bench, 40, &folder.join("panel_3_tapped.png"));
}

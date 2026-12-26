//! The sides that the parts of the screen are set up to stand on.

use sim3x_avionics::suite::settings::{DisplaySetup, Side};

use super::super::bezel::set_display;
use super::super::choosing::opens_list;
use super::Crew;
use crate::unit::act::{Act, Popup, Setup};
use crate::unit::screen;
use crate::unit::state::instruments_side;

/// Where the flight instruments begin while a page stands beside them.
fn begin(crew: &Crew) -> f32 {
    screen::panes(&crew.flier.suite, true).instruments.x
}

#[test]
fn the_side_of_the_instruments_is_not_offered_beside_the_engine_strip() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Setup(Setup::Display));
    let row = |name: &'static str| move |act: &Act| opens_list(act, name);
    for (name, there) in [("EIS Screen Side", true), ("PFD Split Screen Side", false)] {
        crew.reach(row(name));
        assert_eq!(crew.offers(row(name)), there, "{name}");
    }
}

/// Who chose it before could not take it back here.
#[test]
fn a_side_kept_from_before_moves_nothing_beside_the_engine_strip() {
    let mut crew = Crew::aboard();
    let usual = begin(&crew);
    set_display(&mut crew, |display| display.split_side = Side::Right);
    assert!((begin(&crew) - usual).abs() < 0.1);
    // It is kept, and holds again on a display without the strip.
    let kept: DisplaySetup = crew.flier.suite.settings.display;
    assert_eq!(kept.split_side, Side::Right);
    assert_eq!(instruments_side(&kept, true), Side::Left);
    assert_eq!(instruments_side(&kept, false), Side::Right);
    let usual = DisplaySetup::default();
    assert_eq!(instruments_side(&usual, false), Side::Left);
}

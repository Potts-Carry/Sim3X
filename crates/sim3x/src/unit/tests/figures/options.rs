//! Where the options of the instruments have their buttons.

use sim_glass::Rect;

use sim3x_avionics::command::{Command, NavCommand, Select};
use sim3x_avionics::suite::fms::PlanCommand;
use sim3x_avionics::suite::timers::TimerCommand;

use super::super::choosing::opens_list;
use super::super::crew::Crew;
use super::{assert_near, button, placed, window};
use crate::unit::act::{Act, Entry, Popup};

/// Page 145: the window of 355 by 275 pixels at 1 to 1.546, and above its rows that of the
/// sources on page 333, where the aircraft has a choice of them.
#[test]
fn the_options_of_the_instruments_lie_as_in_the_figure() {
    let mut crew = Crew::aboard();
    crew.open(Popup::PfdOptions);
    let whole = window(&crew);
    let size = |of: Rect| [0.0, 0.0, of.w, of.h];
    assert_near("window", size(whole), [0.0, 0.0, 549.0, 538.0]);
    let next = Act::Send(Command::Nav(NavCommand::NextSource));
    let needle = button(&crew, |act| *act == next);
    assert_near("CDI Source", needle, [308.0, 65.5, 137.5, 70.5]);
    let plan = |act: &Act| matches!(act, Act::Send(Command::Plan(PlanCommand::Source(_))));
    let plan = button(&crew, plan);
    assert_near("FPL Source", plan, [104.0, 65.5, 137.5, 70.5]);
    lie_as_on_page_145(&crew, whole.split_top(113.0).1);
    // With the receiver of the satellites alone there is nothing to choose.
    let aircraft = &mut crew.flier.suite.aircraft;
    aircraft.navigators.external = false;
    aircraft.nav_receivers = 0;
    crew.look();
    assert!(!crew.offers(|act| *act == next));
    let whole = window(&crew);
    assert_near("window", size(whole), [0.0, 0.0, 549.0, 425.0]);
    lie_as_on_page_145(&crew, whole);
}

fn lie_as_on_page_145(crew: &Crew, window: Rect) {
    let button = |wanted: &dyn Fn(&Act) -> bool| placed(crew, window, wanted);
    let lists = [
        ("Left Inset Window", [43.5, 65.5, 198.5, 70.0]),
        ("Right Inset Window", [306.0, 65.5, 198.5, 70.0]),
        ("Bearing Pointer 1", [23.0, 178.0, 172.5, 70.5]),
        ("Bearing Pointer 2", [217.0, 178.0, 172.5, 70.5]),
    ];
    for (name, figure) in lists {
        let found = button(&|act| opens_list(act, name));
        assert_near(name, found, figure);
    }
    let reset = Act::Send(Command::Select(Select::ResetG));
    let reset = button(&|act| *act == reset);
    assert_near("Reset G Meter", reset, [421.5, 178.0, 104.5, 70.5]);
    let sends = |wanted: TimerCommand| button(&|act| *act == Act::Send(Command::Timer(wanted)));
    assert_near(
        "Start",
        sends(TimerCommand::Start),
        [25.5, 290.5, 140.0, 70.5],
    );
    assert_near(
        "Reset",
        sends(TimerCommand::Reset),
        [180.0, 290.5, 70.0, 70.5],
    );
    let minimums = button(&|act| *act == Act::Enter(Entry::Minimums));
    assert_near("Minimums", minimums, [285.0, 290.5, 104.5, 70.5]);
}

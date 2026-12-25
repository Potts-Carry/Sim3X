//! Where the pages that list what is kept have their rows.

use sim_glass::{Rect, Theme};

use sim3x_avionics::command::Command;
use sim3x_avionics::suite::fms::{PlanCommand, StoredCommand};
use sim3x_avionics::suite::logs::LogCommand;
use sim3x_avionics::suite::logs::track::{TrackCommand, TrackPart};

use super::super::crew::Crew;
use super::super::logs::on_the_second_flight;
use super::super::painted::Shape;
use super::{assert_near, placed};
use crate::unit::act::{Act, PlanWindow, Popup, Tool};

const PAGE: Rect = Rect::new(720.0, 60.0, 560.0, 686.0);

/// Page 360.
#[test]
fn the_flights_are_in_rows_as_high_as_in_the_figure() {
    let mut crew = on_the_second_flight();
    crew.open(Popup::Tool(Tool::FlightLog));
    for (index, y) in [(0, 48.0), (1, 154.0)] {
        let opens = Act::Open(Popup::Tool(Tool::FlightMap(index, 0)));
        let row = placed(&crew, PAGE, |act| *act == opens);
        assert_near("flight", row, [8.0, y, 538.0, 98.0]);
    }
}

/// Page 364.
#[test]
fn the_tracks_are_in_rows_beneath_the_bar_of_the_memory() {
    let mut crew = Crew::aboard();
    crew.pass(60.0);
    for _ in 0..2 {
        let save = TrackCommand::Save(TrackPart::Entire);
        crew.flier.send(Command::Log(LogCommand::Track(save)));
    }
    crew.open(Popup::Tool(Tool::TrackLog));
    for (index, y) in [(0, 84.0), (1, 183.0)] {
        let opens = Act::Open(Popup::Tool(Tool::SavedTrack(index)));
        let row = placed(&crew, PAGE, |act| *act == opens);
        assert_near("track", row, [15.0, y, 538.0, 91.0]);
    }
    // The first of the twenty parts of the bar is lit as soon as there is a track.
    let bar = Rect::new(PAGE.x + 299.0, PAGE.y + 53.0, 164.0, 21.0);
    let lit = crew.painted_in(bar, Theme::GREEN);
    let used = crew.flier.suite.logs.track.used_percent();
    assert!(used > 0.0 && used <= 5.0, "{used}");
    assert_eq!(lit.len(), 1);
    assert_eq!(lit[0].shape, Shape::Filled);
    assert!((lit[0].at[0].x - bar.x).abs() < 4.0);
}

/// There is no figure of the stored flight plans: they are listed as the flights are.
#[test]
fn the_flight_plans_are_listed_as_the_flights_are() {
    let mut crew = Crew::aboard();
    for _ in 0..2 {
        crew.flier
            .send(Command::Plan(PlanCommand::Stored(StoredCommand::New)));
    }
    crew.open(Popup::Tool(Tool::StoredPlans));
    let first = crew.flier.suite.fms.stored.len() - 2;
    let rows = [first, first + 1].map(|index| {
        let opens = Act::Open(Popup::Plan(PlanWindow::Options(index)));
        placed(&crew, PAGE, |act| *act == opens)
    });
    let [[x, y, wide, tall], next] = rows;
    assert_near("plan", [x, 48.0, wide, tall], [8.0, 48.0, 538.0, 98.0]);
    assert_near("next plan", next, [8.0, y + 106.0, 538.0, 98.0]);
}

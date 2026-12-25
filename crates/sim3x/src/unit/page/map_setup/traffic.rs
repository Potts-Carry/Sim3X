//! What the map shows of the traffic.

use sim3x_avionics::command::{Command, Setting};
use sim3x_avionics::suite::settings::Shown;

use super::super::super::View;
use super::{Field, ranges, switch};

/// The rows of the tab.
pub(super) fn rows(view: &View<'_>) -> Vec<Field> {
    let setup = view.suite.settings.map;
    let hazards = view.suite.settings.hazards;
    let auto = [("Auto", Shown::Auto)];
    let fewer = [("Off", Shown::Off), ("Auto", Shown::Auto)];
    // Takes the page out of the pages, and puts it back.
    let page = Field::either(
        "Traffic Page",
        hazards.traffic.page,
        ["Show", "Hide"],
        |shown| {
            let mut changed = hazards;
            changed.traffic.page = shown;
            Command::Set(Setting::Hazards(changed))
        },
    );
    vec![
        switch(setup, "Traffic Data", |s| &mut s.layers.traffic),
        ranges(setup, "Traffic Symbol", &auto, |s| &mut s.traffic.symbols),
        ranges(setup, "Traffic Label", &fewer, |s| &mut s.traffic.labels),
        ranges(setup, "Traffic Identifier", &fewer, |s| {
            &mut s.traffic.idents
        }),
        switch(setup, "Relative Vectors", |s| {
            &mut s.traffic.relative_vectors
        }),
        page,
    ]
}

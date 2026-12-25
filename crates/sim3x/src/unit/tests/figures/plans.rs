//! Where the window of a plan that came in has what it shows.

use sim_glass::Rect;

use sim3x_avionics::command::Command;
use sim3x_avionics::suite::fms::{Answer, PlanCommand};

use super::super::crew::Crew;
use super::super::ink::Ink;
use super::{assert_near, placed, window_above};
use crate::unit::act::Act;

/// Page 280: 450 pixels by 352, the points of the plan above three buttons with a sign each.
#[test]
fn the_window_of_a_plan_that_came_in_is_laid_out_as_in_the_figure() {
    let mut crew = Crew::aboard();
    crew.on_own_plan();
    let mut plan = crew.flier.suite.fms.plan.clone();
    plan.name = None;
    crew.flier
        .send(Command::Plan(PlanCommand::Receive(Box::new(plan))));
    crew.look();
    let frame = window_above(&crew, 300.0);
    assert_eq!([frame.w, frame.h], [450.0, 352.0]);
    let ink = Ink::of(crew.frame());
    let word = |text: &str| {
        let words = ink.words_in(frame).filter(|word| word.text == text);
        words.last().unwrap().at
    };
    assert!((word("VPBRG KTST").y - frame.y - 145.0).abs() < 1.0);
    for (index, (name, answer)) in [
        ("Ignore", Answer::Ignore),
        ("Store", Answer::Store),
        ("Activate", Answer::Activate),
    ]
    .into_iter()
    .enumerate()
    {
        let act = Act::Send(Command::Plan(PlanCommand::Answer(answer)));
        let button = placed(
            &crew,
            frame,
            |found| matches!(found, Act::All(acts) if acts.contains(&act)),
        );
        assert_near(
            name,
            button,
            [13.0 + 152.0 * index as f32, 248.0, 119.5, 89.5],
        );
        let [x, y, w, h] = button;
        let button = Rect::new(frame.x + x, frame.y + y, w, h);
        assert!((word(name).y - button.y - 74.0).abs() < 1.0, "{name}");
        let above = Rect::new(button.x + 20.0, button.y + 8.0, 80.0, 56.0);
        let drawn = ink
            .fills
            .iter()
            .any(|fill| above.contains(fill.at) && fill.over.w < 80.0);
        let ring = ink.rings.iter().any(|ring| above.contains(ring.at));
        assert!(drawn || ring, "{name} has its sign");
    }
}

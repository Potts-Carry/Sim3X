//! A part of the screen that cannot be drawn, and the rest that can.

use sim_glass::{HitRegion, Rect, Theme, UnitFrame, UnitInput};

use super::crew::Crew;
use super::ink::Ink;
use crate::unit::act::{Act, Page, Popup};
use crate::unit::painter::SCREEN;
use crate::unit::screen::panes;
use crate::unit::{Key, page};

/// The next picture, which may have crossed out parts.
fn next(crew: &mut Crew) -> UnitFrame {
    let Crew {
        unit, flier, now, ..
    } = crew;
    unit.draw(&flier.suite, &flier.world, *now).unwrap()
}

/// Whether a red cross goes from corner to corner of `pane`, from which its ends keep off.
fn crossed(frame: &UnitFrame, pane: Rect) -> bool {
    let near = |a: f32, b: f32| (a - b).abs() < 1.0;
    let pane = pane.inset(12.6);
    let ink = Ink::of(frame);
    let mut lines = ink.lines.iter().filter(|line| line.colour == Theme::RED);
    lines.any(|line| {
        let ends = [line.points.first(), line.points.last()];
        let [Some(from), Some(to)] = ends else {
            return false;
        };
        near(from.x, pane.x)
            && near(from.y, pane.y)
            && near(to.x, pane.right())
            && near(to.y, pane.bottom())
    })
}

#[test]
fn a_page_that_cannot_be_drawn_is_crossed_out_and_the_rest_goes_on() {
    let mut crew = Crew::aboard();
    let area = panes(&crew.flier.suite, true).page.unwrap();
    let body = area.split_bottom(page::BAR_H).0;
    let mut endless = crew.flier.world.more.first().unwrap().clone();
    endless.ident = "X".repeat(400_000);
    crew.unit.state.looked_up = Some(endless);
    crew.unit.state.page = Page::Waypoint;
    let frame = next(&mut crew);
    let refused = crew.unit.refused().unwrap();
    assert!(crossed(&frame, body), "{refused}");
    let ink = Ink::of(&frame);
    assert!(!ink.words.is_empty(), "the instruments go on");
    assert!(!crossed(&frame, SCREEN));
    let in_page = |hit: &HitRegion<Act>| body.contains(hit.rect.centre());
    let pressed = crew.unit.hits.iter().any(in_page);
    assert!(!pressed, "nothing unseen can be pressed");
    assert!(crew.offers(|act| *act == Act::Open(Popup::SelectPage)));
}

#[test]
fn a_display_that_is_out_of_order_takes_only_its_keys() {
    let mut crew = Crew::aboard();
    let frame = crew.unit.out_of_order().unwrap();
    assert!(crossed(&frame, SCREEN));
    let Crew {
        unit, flier, now, ..
    } = &mut crew;
    let turn = UnitInput::Turn {
        knob: sim_glass::Knob::Left,
        ring: sim_glass::KnobRing::Outer,
        detents: 3,
    };
    assert!(
        unit.handle(&turn, &flier.suite, &flier.world, *now)
            .is_empty()
    );
    let nearest = UnitInput::Key(Key::Nearest);
    unit.handle(&nearest, &flier.suite, &flier.world, *now);
    assert!(matches!(unit.state.page, Page::Nearest(_)), "a way out");
    let frame = next(&mut crew);
    assert!(!crossed(&frame, SCREEN));
    let Crew {
        unit, flier, now, ..
    } = &mut crew;
    assert!(
        !unit
            .handle(&turn, &flier.suite, &flier.world, *now)
            .is_empty()
    );
}

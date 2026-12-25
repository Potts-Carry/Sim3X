//! The keys in the upper right of a map, as the guide places them.

use sim_glass::{Rect, Theme, pt};

use sim3x_avionics::suite::settings::Inset;

use super::super::crew::Crew;
use super::super::painted::Shape;
use crate::unit::Key;
use crate::unit::act::{Act, HazardAct, MapAct, Page};

fn hit(crew: &Crew, act: &Act) -> Option<Rect> {
    let mut hits = crew.unit.hits.iter();
    hits.find(|hit| hit.action == *act).map(|hit| hit.rect)
}

#[test]
fn the_keys_of_the_range_stand_60_px_apart_and_stay_whole_wherever_a_map_is() {
    let map = |steps| Act::Map(MapAct::Zoom(steps));
    let traffic = |steps| Act::Hazard(HazardAct::ZoomTraffic(steps));
    let first = |steps| Act::ZoomInset(0, steps);
    let second = |steps| Act::ZoomInset(1, steps);
    let on = |page: Page| {
        let mut crew = Crew::aboard();
        crew.unit.state.show(page);
        crew.pass(0.2);
        crew
    };
    let mut full = Crew::aboard();
    full.flier.suite.settings.pfd.insets = [Inset::Map, Inset::Traffic];
    full.hold(Key::Back);
    let screen = Rect::new(0.0, 60.0, 1_280.0, 684.0);
    let ways: [(&str, &Crew, [Act; 2]); 6] = [
        ("map", &on(Page::Map), [-1, 1].map(map)),
        ("traffic", &on(Page::Traffic), [-1, 1].map(traffic)),
        ("weather", &on(Page::Weather), [-1, 1].map(map)),
        ("chart", &on(Page::Charts), [-1, 1].map(map)),
        ("inset", &full, [-1, 1].map(first)),
        ("second inset", &full, [-1, 1].map(second)),
    ];
    for (name, crew, acts) in ways {
        let [out, closer] = acts.map(|act| hit(crew, &act).unwrap());
        assert_eq!([out.w, out.h], [58.0, 57.0], "{name}");
        assert!((closer.y - out.y - 60.0).abs() < 0.01, "{name}");
        assert!((closer.x - out.x).abs() < 0.01, "{name}");
        for key in [out, closer] {
            assert!(screen.contains(pt(key.x, key.y)), "{name}");
            assert!(screen.contains(pt(key.right(), key.bottom())), "{name}");
        }
    }
}

#[test]
fn the_keys_whose_work_the_knob_does_are_in_one_frame_with_the_way_back() {
    let mut crew = Crew::aboard();
    let framed = |crew: &Crew| {
        let keys = Rect::new(1_218.0, 62.0, 62.0, 214.0);
        let marks = crew.painted_in(keys, Theme::FOCUS).into_iter();
        marks.filter(|mark| mark.shape == Shape::Outline).count()
    };
    assert_eq!(framed(&crew), 1);
    crew.finger(&[pt(960.0, 300.0), pt(980.0, 320.0), pt(1_010.0, 380.0)]);
    assert_eq!(framed(&crew), 1);
    let out = hit(&crew, &Act::Map(MapAct::Zoom(-1))).unwrap();
    let back = hit(&crew, &Act::Map(MapAct::Recentre)).unwrap();
    assert!((back.y - out.y - 148.0).abs() < 0.01);
    crew.tap(&Act::Map(MapAct::Recentre));
    assert_eq!(framed(&crew), 1);
    crew.unit.state.show(Page::Plan);
    crew.look();
    assert!(hit(&crew, &Act::Map(MapAct::Zoom(-1))).is_some());
    assert_eq!(framed(&crew), 0, "there the knob moves the selector");
}

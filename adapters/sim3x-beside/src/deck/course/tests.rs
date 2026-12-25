//! Records in every order.

use super::*;

const HERE: Option<LatLon> = Some(LatLon::new(39.0, -75.0));

fn after(clock_s: f64) -> Course {
    let mut course = Course::default();
    assert_eq!(course.judge(clock_s, HERE, true), Moment::First);
    course
}

#[test]
fn time_goes_on_and_stands_still() {
    let mut course = after(100.0);
    assert_eq!(course.judge(100.5, HERE, false), Moment::After(0.5));
    assert_eq!(course.judge(100.5, HERE, false), Moment::Paused);
    assert_eq!(course.judge(103.5, HERE, true), Moment::After(3.0));
}

#[test]
fn a_record_that_was_overtaken_is_late() {
    let mut course = after(100.0);
    assert_eq!(course.judge(99.96, HERE, false), Moment::Late);
    assert_eq!(
        course.judge(99.98, HERE, false),
        Moment::Late,
        "two of them"
    );
    assert_eq!(course.judge(100.25, HERE, false), Moment::After(0.25));
    assert_eq!(
        course.judge(20.0, HERE, false),
        Moment::Late,
        "one gone astray"
    );
    assert_eq!(course.judge(100.5, HERE, false), Moment::After(0.25));
    assert_eq!(course.judge(20.0, HERE, false), Moment::Late);
}

#[test]
fn a_clock_set_back_begins_another_flight() {
    let mut course = after(100.0);
    assert_eq!(course.judge(0.0, HERE, false), Moment::Late);
    assert_eq!(
        course.judge(0.0, HERE, false),
        Moment::Elsewhere,
        "it loads"
    );
    assert_eq!(course.judge(0.0, HERE, false), Moment::Paused);
    assert_eq!(course.judge(0.5, HERE, false), Moment::After(0.5));
    let mut course = after(100.0);
    assert_eq!(
        course.judge(99.9, HERE, true),
        Moment::Elsewhere,
        "after a silence"
    );
}

#[test]
fn an_aircraft_put_elsewhere_begins_another_flight() {
    let mut course = after(100.0);
    let near = HERE.map(|here| here.moved(90.0, 0.9));
    let far = HERE.map(|here| here.moved(90.0, 5.0));
    assert_eq!(course.judge(100.5, near, false), Moment::After(0.5));
    assert_eq!(course.judge(101.0, far, false), Moment::Elsewhere);
    assert_eq!(course.judge(101.5, far, false), Moment::After(0.5));
    assert_eq!(
        course.judge(101.5, HERE, false),
        Moment::Elsewhere,
        "in a pause"
    );
    assert_eq!(
        course.judge(121.5, far, true),
        Moment::After(20.0),
        "it flew there"
    );
    assert_eq!(course.judge(122.0, None, false), Moment::After(0.5));
}

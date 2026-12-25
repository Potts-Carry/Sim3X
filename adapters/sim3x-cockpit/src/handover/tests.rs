//! The simulator's side sees the newest picture once, and never an old one.

use super::*;

fn picture(shade: u8) -> Picture {
    let mut picture = Picture::default();
    picture.make_room([2, 1]).fill(shade);
    picture
}

#[test]
fn the_newest_picture_is_taken_once() {
    let (handover, now) = (Handover::default(), Instant::now());
    assert_eq!(handover.look(now), Glass::Dark);
    handover.put(picture(1), now);
    // One that was never looked at gives its memory for the next.
    assert_eq!(handover.put(picture(2), now), picture(1));
    assert_eq!(handover.look(now), Glass::New(picture(2)));
    assert_eq!(handover.look(now), Glass::Same);
}

#[test]
fn a_picture_nobody_vouches_for_goes_dark_and_comes_back() {
    let (handover, now) = (Handover::default(), Instant::now());
    handover.put(picture(1), now);
    assert_eq!(handover.look(now), Glass::New(picture(1)));
    let late = now + STALE + Duration::from_millis(1);
    assert_eq!(handover.look(now + STALE), Glass::Same);
    assert_eq!(handover.look(late), Glass::Dark);
    handover.vouch(late);
    assert_eq!(handover.look(late), Glass::Same);
}

#[test]
fn a_picture_taken_away_cannot_be_vouched_for() {
    let (handover, now) = (Handover::default(), Instant::now());
    handover.put(picture(1), now);
    handover.darken();
    handover.vouch(now);
    assert_eq!(handover.look(now), Glass::Dark);
    handover.put(picture(3), now);
    assert_eq!(handover.look(now), Glass::New(picture(3)));
}

#[test]
fn looking_does_not_wait() {
    let (handover, now) = (Handover::default(), Instant::now());
    handover.put(picture(1), now);
    handover.with(|_| assert_eq!(handover.look(now), Glass::Busy));
}

#[test]
fn memory_goes_round() {
    let (handover, now) = (Handover::default(), Instant::now());
    handover.put(picture(1), now);
    let Glass::New(taken) = handover.look(now) else {
        panic!("a picture waits");
    };
    let place = taken.rgba().as_ptr();
    handover.give_back(taken);
    assert_eq!(handover.put(picture(2), now).rgba().as_ptr(), place);
}

#[test]
fn a_picture_in_shared_memory_overtakes_one_that_waits() {
    let handover = Handover::default();
    let now = Instant::now();
    handover.put(Picture::default(), now);
    handover.overtake(now);
    assert_eq!(handover.look(now), Glass::Same);
    // It is the present one even if none came through main memory before.
    let fresh = Handover::default();
    fresh.overtake(now);
    assert!(fresh.is_live(now));
    assert_eq!(fresh.look(now + STALE + STALE), Glass::Dark);
}

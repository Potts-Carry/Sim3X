use sim3x_avionics::sensed::Standby;

use super::*;

fn banked(roll_deg: f64) -> Sensed {
    let attitude = Some(Attitude {
        roll_deg,
        ..Attitude::default()
    });
    Sensed {
        attitude,
        standby: Some(Standby {
            attitude,
            ..Standby::default()
        }),
        ..Sensed::default()
    }
}

/// After how many seconds with this bank the reference and the standby have their attitude.
fn found_after(mut alignment: Alignment, roll_deg: f64) -> [Option<u32>; 2] {
    let mut found = [None; 2];
    for second in 0..120 {
        let mut sensed = banked(roll_deg);
        alignment.step(&mut sensed, 1.0);
        let standby = sensed.standby.and_then(|standby| standby.attitude);
        for (found, attitude) in found.iter_mut().zip([sensed.attitude, standby]) {
            if attitude.is_some() && found.is_none() {
                *found = Some(second);
            }
        }
    }
    found
}

#[test]
fn the_wings_must_be_level_for_the_reference_after_the_power_comes_on() {
    let powered_up = Alignment::powered_up();
    assert_eq!(found_after(powered_up, 3.0), [Some(30), Some(29)]);
    assert_eq!(found_after(powered_up, 25.0), [None, Some(29)]);
}

#[test]
fn an_aircraft_found_in_the_air_has_aligned_long_ago() {
    assert_eq!(found_after(Alignment::found(false), 25.0), [Some(0); 2]);
    assert_eq!(
        found_after(Alignment::found(true), 0.0),
        [Some(30), Some(29)]
    );
}

#[test]
fn an_attitude_that_returns_is_usable_while_it_settles() {
    let mut alignment = Alignment::found(false);
    let mut step = |mut sensed: Sensed| {
        alignment.step(&mut sensed, 1.0);
        (sensed.attitude.is_some(), sensed.aligning)
    };
    assert_eq!(step(banked(0.0)), (true, None));
    assert_eq!(step(Sensed::default()), (false, None));
    for second in 1..10 {
        let (is_given, done) = step(banked(0.0));
        assert!(is_given);
        assert!((done.unwrap() - f64::from(second) / 10.0).abs() < 1e-9);
    }
    assert_eq!(step(banked(0.0)), (true, None));
}

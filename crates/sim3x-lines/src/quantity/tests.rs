use super::*;

const NO_NUMBERS: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// Checks that a quantity takes both `ends` as they are, and nothing beyond them.
fn holds<T>(new: fn(f64) -> Result<T, Refused>, get: fn(T) -> f64, ends: [f64; 2]) {
    let [least, most] = ends;
    for value in ends {
        assert_eq!(new(value).map(get), Ok(value));
    }
    let beyond = [least.next_down(), most.next_up()];
    for value in beyond.into_iter().chain(NO_NUMBERS) {
        assert_eq!(new(value).err(), Some(Refused::ValueOutOfRange), "{value}");
    }
}

#[test]
fn a_quantity_reaches_to_both_ends_of_its_range_and_is_a_number() {
    let all = f64::MAX;
    holds(Direction::new, Direction::get, [0.0, 360.0]);
    holds(Offset::new, Offset::get, [-180.0, 180.0]);
    holds(SlopeOffset::new, SlopeOffset::get, [-all, all]);
    holds(Miles::new, Miles::get, [0.0, all]);
    holds(Seconds::new, Seconds::get, [0.0, all]);
    holds(PressureAltitude::new, PressureAltitude::get, [-2e3, 1e5]);
    holds(Height::new, Height::get, [-2e3, 2e5]);
    holds(GroundSpeed::new, GroundSpeed::get, [0.0, 2e3]);
    holds(Accuracy::new, Accuracy::get, [0.0, all]);
    holds(Latitude::new, Latitude::get, [-90.0, 90.0]);
    holds(Longitude::new, Longitude::get, [-180.0, 180.0]);
}

#[test]
fn a_volume_stops_at_the_ends_of_its_control() {
    let set = |share| Volume::new(share).map(Volume::get);
    assert_eq!([0.0, 0.7, 1.0].map(set), [Ok(0.0), Ok(0.7), Ok(1.0)]);
    assert_eq!([-0.1, 1.1].map(set), [Ok(0.0), Ok(1.0)]);
}

#[test]
fn a_volume_that_is_no_number_is_refused() {
    for share in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(Volume::new(share), Err(Refused::ValueOutOfRange), "{share}");
    }
}

#[test]
fn no_time_is_the_shortest_there_is() {
    assert_eq!(Ok(Seconds::ZERO), Seconds::new(0.0));
}

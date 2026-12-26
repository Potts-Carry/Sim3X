use super::*;

const NOON_S: f64 = 1_798_113_600.0;

#[test]
fn enough_satellites_for_a_position_are_over_every_place_at_any_time() {
    for (lat, lon) in [(39.7, -75.6), (0.0, 0.0), (-33.9, 151.2), (69.7, 19.0)] {
        for hour in 0_u8..24 {
            let utc_s = NOON_S + f64::from(hour) * 3_600.0;
            let seen = in_view(LatLon::new(lat, lon), utc_s);
            let used = seen.iter().filter(|seen| seen.used).count();
            assert!((5..=16).contains(&used), "{lat} {lon} {hour}: {used}");
            for seen in seen {
                assert!((0.0..=90.0).contains(&seen.elevation_deg));
                assert!((0.0..360.0).contains(&seen.azimuth_deg));
                assert!((0.0..=1.0).contains(&seen.signal));
            }
        }
    }
}

/// Their orbits are tilted by 55 degrees, so none comes to the zenith of a place in the far
/// north, and there is a hole in its northern sky for a place south of the tilt.
#[test]
fn the_sky_has_its_hole_toward_the_pole() {
    for hour in 0_u8..24 {
        let utc_s = NOON_S + f64::from(hour) * 3_600.0;
        for seen in in_view(LatLon::new(40.0, -75.0), utc_s) {
            let off_north = seen.azimuth_deg.min(360.0 - seen.azimuth_deg);
            let in_the_hole = off_north < 15.0 && (30.0..50.0).contains(&seen.elevation_deg);
            assert!(!in_the_hole, "{seen:?}");
        }
    }
}

#[test]
fn a_satellite_is_back_at_its_place_after_a_sidereal_day() {
    let at = LatLon::new(39.7, -75.6);
    let (today, tomorrow) = (in_view(at, NOON_S), in_view(at, NOON_S + SIDEREAL_DAY_S));
    assert_eq!(today.len(), tomorrow.len());
    for (today, tomorrow) in today.iter().zip(&tomorrow) {
        assert_eq!(today.prn, tomorrow.prn);
        assert!((today.elevation_deg - tomorrow.elevation_deg).abs() < 0.1);
    }
    let later = in_view(at, NOON_S + 3_600.0);
    assert_ne!(later, today, "and meanwhile they move");
}

//! Who is called at an airport.

use sim3x_avionics::demo::World;
use sim3x_avionics::navdata::{AirportFrequency, COMMON_TRAFFIC, NavDb};

use super::heard;

#[test]
fn a_tower_that_leaves_its_frequency_to_the_traffic_is_named_so() {
    let mut airport = World::default().airport("KTST").unwrap();
    let any = airport.frequencies[0].clone();
    let channel = |(service, khz, common): (&str, u32, bool)| AirportFrequency {
        service: service.to_owned(),
        khz,
        notes: common
            .then(|| COMMON_TRAFFIC.to_owned())
            .into_iter()
            .collect(),
        ..any.clone()
    };
    for (channels, wanted) in [
        (vec![("Ground", 121_700, false)], None),
        (vec![("Unicom", 122_800, true)], Some(("CTAF", 122_800))),
        (vec![("Unicom", 122_800, false)], Some(("Unicom", 122_800))),
        (
            vec![("Unicom", 122_800, true), ("Tower", 118_300, false)],
            Some(("Tower", 118_300)),
        ),
        (
            vec![("Tower", 118_300, true)],
            Some(("Tower/CTAF", 118_300)),
        ),
    ] {
        airport.frequencies = channels.into_iter().map(channel).collect();
        assert_eq!(heard(&airport), wanted);
    }
}

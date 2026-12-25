extern crate std;

use std::string::ToString;
use std::vec::Vec;

use super::*;

const REFUSED: Option<Refused> = Some(Refused::FrequencyOutOfRange);

/// Every channel among the frequencies around both bands.
fn channels<T>(new: impl Fn(u32) -> Result<T, Refused>) -> Vec<T> {
    (100_000..=140_000)
        .filter_map(|khz| new(khz).ok())
        .collect()
}

#[test]
fn a_communication_radio_has_the_channels_of_its_band_to_both_ends() {
    assert_eq!(ComChannel::new(118_000).map(ComChannel::khz), Ok(118_000));
    assert_eq!(ComChannel::new(136_990).map(ComChannel::khz), Ok(136_990));
    for khz in [0, 117_975, 117_995, 136_995, 137_000, u32::MAX] {
        assert_eq!(ComChannel::new(khz).err(), REFUSED, "{khz}");
    }
}

#[test]
fn a_navigation_receiver_has_the_channels_of_its_band_to_both_ends() {
    assert_eq!(NavChannel::new(108_000).map(NavChannel::khz), Ok(108_000));
    assert_eq!(NavChannel::new(117_950).map(NavChannel::khz), Ok(117_950));
    for khz in [0, 107_950, 118_000, u32::MAX] {
        assert_eq!(NavChannel::new(khz).err(), REFUSED, "{khz}");
    }
}

#[test]
fn within_a_tenth_of_a_megahertz_a_communication_radio_has_four_wide_and_twelve_narrow_channels() {
    let names = (121_500..121_600).filter(|khz| ComChannel::new(*khz).is_ok());
    let expected = [0, 5, 10, 15, 25, 30, 35, 40, 50, 55, 60, 65, 75, 80, 85, 90];
    assert_eq!(
        names.collect::<Vec<_>>(),
        expected.map(|above| 121_500 + above)
    );
}

#[test]
fn navigation_channels_are_fifty_kilohertz_apart() {
    for khz in [110_301, 110_305, 110_325, 110_349] {
        assert_eq!(NavChannel::new(khz).err(), REFUSED, "{khz}");
    }
    assert!(NavChannel::new(110_350).is_ok());
}

#[test]
fn no_channel_is_missing_or_too_many() {
    assert_eq!(channels(ComChannel::new).len(), 190 * 16);
    assert_eq!(channels(NavChannel::new).len(), 200);
}

#[test]
fn a_channel_is_written_as_its_band_writes_it() {
    let com = [118_000, 121_500, 132_005].map(|khz| ComChannel::new(khz).unwrap().to_string());
    assert_eq!(com, ["118.000", "121.500", "132.005"]);
    let nav = [108_000, 110_300, 113_050].map(|khz| NavChannel::new(khz).unwrap().to_string());
    assert_eq!(nav, ["108.00", "110.30", "113.05"]);
}

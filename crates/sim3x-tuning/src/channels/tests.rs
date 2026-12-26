use super::*;

fn com(khz: u32) -> ComChannel {
    ComChannel::new(khz).unwrap()
}

fn nav(khz: u32) -> NavChannel {
    NavChannel::new(khz).unwrap()
}

#[test]
fn whole_megahertz_go_round_at_the_ends_of_the_band() {
    let speech = [(1, 118_975), (-1, 135_975), (19, 136_975), (-38, 136_975)];
    for (clicks, khz) in speech {
        assert_eq!(com_by_megahertz(com(136_975), clicks), com(khz), "{clicks}");
    }
    let navigation = [(1, 108_950), (-1, 116_950), (10, 117_950)];
    for (clicks, khz) in navigation {
        assert_eq!(nav_by_megahertz(nav(117_950), clicks), nav(khz), "{clicks}");
    }
}

#[test]
fn channels_go_round_within_their_megahertz() {
    let wide = |khz, clicks| com_by_channel(com(khz), clicks, ComSpacing::Wide).khz();
    assert_eq!([wide(121_975, 1), wide(121_000, -1)], [121_000, 121_975]);
    // From a narrow channel the first click goes to the neighbour.
    assert_eq!([wide(121_010, 1), wide(121_010, -1)], [121_025, 121_000]);
    let by_channel = |khz, clicks| nav_by_channel(nav(khz), clicks).khz();
    assert_eq!(
        [by_channel(110_950, 1), by_channel(110_000, -1)],
        [110_000, 110_950]
    );
}

#[test]
fn narrow_steps_go_through_every_name_and_no_other() {
    let mut channel = com(121_000);
    let mut names = [0; 5];
    for name in &mut names {
        channel = com_by_channel(channel, 1, ComSpacing::Narrow);
        *name = channel.khz();
    }
    assert_eq!(names, [121_005, 121_010, 121_015, 121_025, 121_030]);
    let last = com_by_channel(com(121_000), -1, ComSpacing::Narrow);
    assert_eq!(last, com(121_990));
}

#[test]
fn as_many_clicks_as_there_can_be_still_lead_to_a_channel() {
    for clicks in [i32::MIN, i32::MAX] {
        for spacing in [ComSpacing::Wide, ComSpacing::Narrow] {
            let turned = com_by_channel(com(121_500), clicks, spacing).khz();
            assert_eq!(turned / 1_000, 121);
        }
        assert_eq!(com_by_megahertz(com(121_500), clicks).khz() % 1_000, 500);
        assert_eq!(nav_by_megahertz(nav(110_300), clicks).khz() % 1_000, 300);
        assert_eq!(nav_by_channel(nav(110_300), clicks).khz() / 1_000, 110);
    }
}

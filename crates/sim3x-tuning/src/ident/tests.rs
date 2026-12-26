use super::*;

fn station(khz: u32, name: &str) -> (NavChannel, StationIdent) {
    (
        NavChannel::new(khz).unwrap(),
        StationIdent::new(name).unwrap(),
    )
}

#[test]
fn a_name_is_there_when_it_was_heard_for_long_enough() {
    let sent = station(117_400, "UBG");
    let mut decoder = Decoder::default();
    assert_eq!(decoder.name(sent, 0.0), None);
    let named = [10.0, 4.75, 0.25].map(|step_s| {
        decoder.follow(Some(sent), step_s);
        decoder.name(sent, 5.0).is_some()
    });
    assert_eq!(named, [false, false, true]);
    assert_eq!(decoder.name(sent, 5.0), Some(sent.1));
}

#[test]
fn silence_another_name_and_another_channel_begin_anew() {
    let sent = station(117_400, "UBG");
    for between in [
        None,
        Some(station(117_400, "ABC")),
        Some(station(115_400, "UBG")),
    ] {
        let mut decoder = Decoder::default();
        decoder.follow(Some(sent), 0.0);
        decoder.follow(Some(sent), 5.0);
        decoder.follow(between, 5.0);
        assert_eq!(decoder.name(sent, 5.0), None, "{between:?}");
        if let Some(other) = between {
            assert_eq!(decoder.name(other, 5.0), None);
        }
        decoder.follow(Some(sent), 5.0);
        assert_eq!(decoder.name(sent, 5.0), None, "{between:?}");
        decoder.follow(Some(sent), 5.0);
        assert_eq!(decoder.name(sent, 5.0), Some(sent.1));
    }
}

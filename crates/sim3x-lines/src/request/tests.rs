extern crate std;

use std::vec::Vec;

use super::*;
use crate::TransponderMode;

/// One request of every kind for `radio`, and those for the transponder.
fn every_kind(radio: Radio) -> Vec<RadioRequest> {
    let com = ComChannel::new(121_500).unwrap();
    let nav = NavChannel::new(110_300).unwrap();
    let volume = Volume::new(0.5).unwrap();
    let com = [
        ComRequest::Swap,
        ComRequest::Standby(com),
        ComRequest::Active(com),
        ComRequest::Volume(volume),
        ComRequest::Squelch(true),
        ComRequest::Monitor(true),
    ];
    let nav = [
        NavRequest::Swap,
        NavRequest::Standby(nav),
        NavRequest::Active(nav),
        NavRequest::Volume(volume),
    ];
    let transponder = [
        TransponderRequest::Code(Code::VISUAL),
        TransponderRequest::VisualCode,
        TransponderRequest::Mode(TransponderMode::Altitude),
        TransponderRequest::Ident,
        TransponderRequest::FlightId(FlightId::new("TEST12").unwrap()),
        TransponderRequest::Broadcast(true),
    ];
    let com = com.map(|request| RadioRequest::Com(radio, request));
    let nav = nav.map(|request| RadioRequest::Nav(radio, request));
    let transponder = transponder.map(RadioRequest::Transponder);
    com.into_iter().chain(nav).chain(transponder).collect()
}

#[test]
fn every_kind_of_request_is_told_from_every_other() {
    let requests = every_kind(Radio::First);
    for (place, request) in requests.iter().enumerate() {
        let same = requests.iter().position(|other| other == request);
        assert_eq!(same, Some(place), "{request:?}");
    }
}

#[test]
fn a_request_goes_to_the_unit_that_has_the_radio() {
    for (radio, unit) in [
        (Radio::First, UnitId::Navigator),
        (Radio::Second, UnitId::SecondRadio),
    ] {
        for request in every_kind(radio) {
            let expected = match request {
                RadioRequest::Com(..) | RadioRequest::Nav(..) => unit,
                RadioRequest::Transponder(_) => UnitId::Transponder,
            };
            assert_eq!(request.unit(), expected, "{request:?}");
        }
    }
}

#[test]
fn radios_are_counted_from_zero_and_there_are_two() {
    assert_eq!(Radio::numbered(0), Ok(Radio::First));
    assert_eq!(Radio::numbered(1), Ok(Radio::Second));
    for number in [2, u8::MAX] {
        assert_eq!(Radio::numbered(number), Err(Refused::NoSuchRadio));
    }
}

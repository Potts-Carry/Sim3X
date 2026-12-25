use super::*;

const REFUSED: Option<Refused> = Some(Refused::ValueOutOfRange);

#[test]
fn a_flight_identification_has_up_to_eight_capitals_and_figures() {
    for id in ["A", "TEST12", "AZ09AZ09"] {
        assert_eq!(FlightId::new(id).unwrap().as_str(), id);
    }
    assert_eq!(FlightId::new("ABCDEFGH9").err(), REFUSED);
}

#[test]
fn a_flight_identification_has_no_other_signs() {
    for id in ["test12", "TEST-12", "TEST 12", " ", "TEST\0", "TÉST", "１"] {
        assert_eq!(FlightId::new(id).err(), REFUSED, "{id:?}");
    }
}

#[test]
fn an_empty_flight_identification_says_that_none_is_set() {
    let none = FlightId::new("").unwrap();
    assert!(none.is_empty());
    assert_eq!(none.as_str(), "");
    assert!(!FlightId::new("0").unwrap().is_empty());
}

#[test]
fn a_station_is_named_by_up_to_eight_signs() {
    for ident in ["A", "TSV", "I-TSV", "ABCDEFGH"] {
        assert_eq!(StationIdent::new(ident).unwrap().as_str(), ident);
    }
    for ident in ["", "ABCDEFGHI", "TS V", "T\n", "É"] {
        assert_eq!(StationIdent::new(ident).err(), REFUSED, "{ident:?}");
    }
}

#[test]
fn names_of_different_length_are_different() {
    assert_ne!(FlightId::new("A"), FlightId::new("AA"));
    assert_eq!(FlightId::new("AA"), FlightId::new("AA"));
}

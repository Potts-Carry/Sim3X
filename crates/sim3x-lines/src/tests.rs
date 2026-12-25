use super::*;

/// Compiles only for plain values, which own no memory elsewhere.
const fn is_plain<T: Copy + 'static>() {}

#[test]
fn whatever_stands_on_a_line_is_a_plain_value() {
    is_plain::<UnitId>();
    is_plain::<SupplyInput>();
    is_plain::<RadioState>();
    is_plain::<TransponderState>();
    is_plain::<ToTransponder>();
    is_plain::<DataLinkState>();
    is_plain::<PositionReport>();
    is_plain::<RadioRequest>();
    is_plain::<Refused>();
}

#[test]
fn a_supply_that_is_off_is_neither_untold_nor_without_a_reading() {
    let off = SupplyInput::Volts(0.0);
    assert_ne!(off, SupplyInput::NotTold);
    assert_ne!(off, SupplyInput::NoReading);
    assert_ne!(SupplyInput::NotTold, SupplyInput::NoReading);
}

#[test]
fn a_position_with_zeros_is_not_one_without_values() {
    let bare = PositionReport {
        latitude: Latitude::new(0.0).unwrap(),
        longitude: Longitude::new(0.0).unwrap(),
        height: None,
        ground_speed: None,
        track: None,
        kind: None,
        accuracy: None,
        utc: None,
    };
    let zeros = [
        PositionReport {
            height: Height::new(0.0).ok(),
            ..bare
        },
        PositionReport {
            ground_speed: GroundSpeed::new(0.0).ok(),
            ..bare
        },
        PositionReport {
            track: Direction::new(0.0).ok(),
            ..bare
        },
        PositionReport {
            accuracy: Accuracy::new(0.0).ok(),
            ..bare
        },
        PositionReport {
            utc: Seconds::new(0.0).ok(),
            ..bare
        },
    ];
    for zero in zeros {
        assert_ne!(zero, bare);
    }
    let plain = PositionReport {
        kind: Some(PositionKind::Unaugmented),
        ..bare
    };
    assert_ne!(plain, bare);
}

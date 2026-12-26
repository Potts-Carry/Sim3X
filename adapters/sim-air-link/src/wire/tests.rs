use super::*;

pub(crate) fn some_air() -> Air {
    let mut air = Air {
        is_reported: true,
        temperature_c: 11.5,
        dewpoint_c: -3.0,
        pressure_pa: 99_000.0,
        sea_level_pa: 101_200.0,
        visibility_m: 8_000.0,
        precipitation: 0.25,
        precipitation_at_ground: 0.5,
        wind_from_deg: 270.0,
        wind_m_s: 7.0,
        turbulence: 0.1,
        ..Air::default()
    };
    air.winds[1] = Some(Wind {
        altitude_m: 600.0,
        from_deg: 280.0,
        speed_m_s: 12.0,
        gust_m_s: 15.0,
        turbulence: 0.2,
    });
    air.clouds[2] = Some(Cloud {
        kind: 2.0,
        cover: 0.75,
        base_m: 900.0,
        top_m: 1_500.0,
    });
    air
}

const POINT: Point = Point {
    latitude_deg: 39.13,
    longitude_deg: -75.47,
    altitude_m: 18.0,
};

#[test]
fn both_come_as_they_were_sent() {
    let asked = question(7, &POINT);
    assert_eq!(asked.len(), QUESTION_LENGTH);
    assert_eq!(read_question(&asked), Some((7, POINT)));
    let told = answer(8, Some(&some_air()));
    assert_eq!(told.len(), ANSWER_LENGTH);
    assert_eq!(read_answer(&told), Some((8, Some(some_air()))));
    assert_eq!(read_answer(&answer(9, None)), Some((9, None)));
}

#[test]
fn what_is_cut_off_too_long_or_something_else_is_neither() {
    let (asked, told) = (question(7, &POINT), answer(8, Some(&some_air())));
    for length in 0..asked.len() {
        assert_eq!(read_question(&asked[..length]), None, "{length}");
    }
    for length in 0..told.len() {
        assert_eq!(read_answer(&told[..length]), None, "{length}");
    }
    for datagram in [asked, told] {
        let longer = [datagram.as_slice(), &[0]].concat();
        assert_eq!(read_question(&longer), None);
        assert_eq!(read_answer(&longer), None);
        let mut other = datagram.clone();
        other[3] = 2;
        assert_eq!((read_question(&other), read_answer(&other)), (None, None));
    }
}

#[test]
fn a_point_that_is_nowhere_is_no_question() {
    for wrong in [
        Point {
            latitude_deg: 91.0,
            ..POINT
        },
        Point {
            longitude_deg: f64::NAN,
            ..POINT
        },
        Point {
            altitude_m: f64::INFINITY,
            ..POINT
        },
    ] {
        assert_eq!(read_question(&question(1, &wrong)), None, "{wrong:?}");
    }
}

#[test]
fn air_that_there_cannot_be_is_not_known() {
    let wrong: [fn(&mut Air); 6] = [
        |air| *air = Air::default(),
        |air| air.temperature_c = f32::NAN,
        |air| air.sea_level_pa = 0.0,
        |air| air.wind_m_s = -1.0,
        |air| air.visibility_m = f32::INFINITY,
        |air| air.precipitation = f32::NAN,
    ];
    for (index, spoil) in wrong.into_iter().enumerate() {
        let mut air = some_air();
        spoil(&mut air);
        assert_eq!(
            read_answer(&answer(3, Some(&air))),
            Some((3, None)),
            "{index}"
        );
    }
    // Another program may send it all the same.
    let mut told = answer(3, Some(&some_air()));
    told[9..13].copy_from_slice(&f32::NAN.to_le_bytes());
    assert_eq!(read_answer(&told), Some((3, None)));
}

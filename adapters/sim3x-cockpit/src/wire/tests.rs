//! What is written is read again, and nothing else is.

use super::*;

const SAID: [Said; 6] = [
    Said::Touch {
        phase: Phase::Down,
        at: [0.5, 767.5],
    },
    Said::Touch {
        phase: Phase::Cancel,
        at: [-3.0, 9.0],
    },
    Said::Wheel {
        at: [12.0, 34.0],
        rows: -2.0,
    },
    Said::Control(Control::Menu, Worked::Pressed),
    Said::Control(Control::Wheel, Worked::Released),
    Said::Control(Control::Altitude, Worked::Turned(-10)),
];

#[test]
fn what_is_said_is_understood() {
    let mut wire = Vec::new();
    for said in SAID {
        write_told(&mut wire, Told::Said(said)).unwrap();
    }
    write_told(&mut wire, Told::Here).unwrap();
    let mut from = wire.as_slice();
    for said in SAID {
        assert_eq!(read_told(&mut from).unwrap(), Told::Said(said));
    }
    assert_eq!(read_told(&mut from).unwrap(), Told::Here);
    assert!(from.is_empty());
}

#[test]
fn every_control_has_a_number_of_its_own() {
    for control in Control::ALL {
        assert_eq!(Control::of(control as u8), Some(control));
    }
}

#[test]
fn what_no_cockpit_says_is_refused() {
    let nan = f32::NAN.to_le_bytes();
    let mut no_place = vec![TOUCH, 9, 0];
    no_place.extend(nan);
    no_place.extend(nan);
    for wrong in [
        no_place,
        vec![TOUCH, 3, 0, 1, 2],
        vec![CONTROL, 3, 200, 0, 0],
        vec![CONTROL, 3, 0, 7, 0],
        vec![99, 0],
        vec![TOUCH, 255],
        vec![DEVICE, 2, 1, 2],
        vec![ANSWER, 1, 2],
        vec![FREE, 0],
    ] {
        let read = read_told(&mut wrong.as_slice());
        assert!(matches!(read, Err(CockpitError::Foreign(_))), "{wrong:?}");
    }
}

#[test]
fn what_is_said_of_textures_is_understood() {
    let texture = |number| Texture {
        bytes: 3_276_800 + number,
        memory: u64::MAX - number,
        semaphore: 0x1_0000_0000 + number,
    };
    let offer = Offer {
        process: 0xFEDC_BA98,
        textures: (0..3).map(texture).collect(),
    };
    let ready = Ready {
        texture: 2,
        number: 1 << 40,
    };
    let mut wire = Vec::new();
    write_offer(&mut wire, &offer).unwrap();
    write_ready(&mut wire, ready).unwrap();
    let mut from = wire.as_slice();
    let mut none = Picture::default();
    assert_eq!(
        read_shown(&mut from, &mut none).unwrap(),
        Shown::Offer(offer)
    );
    assert_eq!(
        read_shown(&mut from, &mut none).unwrap(),
        Shown::Ready(ready)
    );
    assert!(from.is_empty());
    let all = [
        Told::Device(std::array::from_fn(|place| place as u8)),
        Told::Answer(true),
        Told::Answer(false),
        Told::Free(2),
    ];
    let mut wire = Vec::new();
    for told in all {
        write_told(&mut wire, told).unwrap();
    }
    let mut from = wire.as_slice();
    assert_eq!(all.map(|_| read_told(&mut from).unwrap()), all);
}

#[test]
fn an_offer_of_no_possible_number_of_textures_is_refused() {
    for count in [0, MOST_TEXTURES as u8 + 1, u8::MAX] {
        let mut wire = vec![OFFER, count];
        wire.extend([0; 256]);
        let read = read_shown(&mut wire.as_slice(), &mut Picture::default());
        assert!(matches!(read, Err(CockpitError::Foreign(_))), "{count}");
    }
}

#[test]
fn a_picture_arrives_as_it_was() {
    let rgba: Vec<u8> = (0..24).collect();
    let mut wire = Vec::new();
    write_picture(&mut wire, [3, 2], &rgba).unwrap();
    write_same(&mut wire).unwrap();
    write_dark(&mut wire).unwrap();
    let (mut from, mut picture) = (wire.as_slice(), Picture::default());
    assert_eq!(read_shown(&mut from, &mut picture).unwrap(), Shown::Picture);
    assert_eq!((picture.size(), picture.rgba()), ([3, 2], rgba.as_slice()));
    assert_eq!(read_shown(&mut from, &mut picture).unwrap(), Shown::Same);
    assert_eq!(read_shown(&mut from, &mut picture).unwrap(), Shown::Dark);
}

#[test]
fn a_picture_of_no_possible_size_is_refused_before_there_is_room_for_it() {
    for size in [[0_u16, 5], [5, u16::MAX]] {
        let mut wire = vec![PICTURE];
        size.iter().for_each(|side| wire.extend(side.to_le_bytes()));
        let mut picture = Picture::default();
        let read = read_shown(&mut wire.as_slice(), &mut picture);
        assert!(matches!(read, Err(CockpitError::Foreign(_))));
        assert!(picture.rgba().is_empty());
    }
}

#[test]
fn only_one_of_us_is_greeted() {
    let mut hello = Vec::new();
    greet(&mut hello, [1_024, 768]).unwrap();
    assert_eq!(greeted(&mut hello.as_slice()).unwrap(), [1_024, 768]);
    let mut newer = hello.clone();
    let mut other = hello.clone();
    other[10] = 1;
    let read = greeted(&mut other.as_slice());
    assert!(matches!(read, Err(CockpitError::Foreign(_))));
    newer[8] = 200;
    let read = greeted(&mut newer.as_slice());
    assert!(matches!(
        read,
        Err(CockpitError::OtherVersion { other: 200, .. })
    ));
    let read = greeted(&mut b"GET / HTTP/1.1\r\n".as_slice());
    assert!(matches!(read, Err(CockpitError::Foreign(_))));
}

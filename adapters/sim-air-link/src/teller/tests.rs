use super::*;
use crate::Asker;
use crate::wire::tests::some_air;

const PATIENCE: Duration = Duration::from_secs(10);
const POINT: Point = Point {
    latitude_deg: 39.13,
    longitude_deg: -75.47,
    altitude_m: 18.0,
};

fn both() -> (Teller, Asker) {
    let teller = Teller::open(0).unwrap();
    let asker = Asker::open(teller.address().unwrap()).unwrap();
    (teller, asker)
}

/// Works until there is something. A datagram takes a moment, also on this computer.
fn at_last<T>(mut work: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + PATIENCE;
    loop {
        if let Some(done) = work() {
            return done;
        }
        assert!(Instant::now() < end, "it never came");
        std::thread::yield_now();
    }
}

#[test]
fn a_question_is_answered_by_its_number() {
    let (mut teller, mut asker) = both();
    assert_eq!(teller.question(Instant::now()), None);
    assert_eq!(asker.answer(), None);
    let number = asker.ask(&POINT);
    let question = at_last(|| teller.question(Instant::now()));
    assert_eq!(question.point, POINT);
    teller.answer(&question, Some(&some_air()));
    let answer = at_last(|| asker.answer());
    assert_eq!((answer.number, answer.air), (number, Some(some_air())));
    let other = asker.ask(&POINT);
    assert_ne!(other, number);
    let question = at_last(|| teller.question(Instant::now()));
    teller.answer(&question, None);
    let answer = at_last(|| asker.answer());
    assert_eq!((answer.number, answer.air), (other, None));
}

#[test]
fn however_many_ask_there_are_ten_a_second() {
    let (mut teller, mut asker) = both();
    for _ in 0..40 {
        asker.ask(&POINT);
    }
    let start = Instant::now();
    at_last(|| teller.question(start));
    // A second of frames, on a clock of its own.
    let given = (1..=100)
        .filter(|frame| {
            let now = start + Duration::from_millis(10 * frame);
            teller.question(now).is_some()
        })
        .count();
    assert!((1..=10).contains(&given), "{given}");
}

#[test]
fn what_is_no_question_does_not_hold_up_the_next() {
    let (mut teller, mut asker) = both();
    let other = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = teller.address().unwrap();
    for datagram in [&[0_u8; 2_000][..], b"", b"something else"] {
        other.send_to(datagram, address).unwrap();
    }
    asker.ask(&POINT);
    let question = at_last(|| teller.question(Instant::now()));
    assert_eq!(question.point, POINT);
}

#[test]
fn a_program_that_is_gone_or_not_there_yet_does_no_harm() {
    let (mut teller, mut asker) = both();
    asker.ask(&POINT);
    let question = at_last(|| teller.question(Instant::now()));
    drop(asker);
    teller.answer(&question, None);
    let mut asker = Asker::open(teller.address().unwrap()).unwrap();
    asker.ask(&POINT);
    at_last(|| teller.question(Instant::now()));

    let address = teller.address().unwrap();
    drop(teller);
    asker.ask(&POINT);
    assert_eq!(asker.answer(), None);
    let mut teller = Teller::open(address.port()).unwrap();
    let number = at_last(|| {
        let number = asker.ask(&POINT);
        std::thread::sleep(Duration::from_millis(5));
        let question = teller.question(Instant::now())?;
        teller.answer(&question, Some(&some_air()));
        Some(number)
    });
    assert!(at_last(|| asker.answer()).number <= number);
}

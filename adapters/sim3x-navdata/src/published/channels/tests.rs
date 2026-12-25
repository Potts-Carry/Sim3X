use sim3x_avionics::navdata::{AirportFrequency, FrequencyUse};

use super::{Channel, landing_aids, list};

/// The list of an airport with rows of a frequency, a use and a sector.
fn listed(rows: &[(&str, &str, &str)]) -> Vec<AirportFrequency> {
    let channel = |(khz, used, sector): &(&str, &str, &str)| {
        let text = |word: &str| word.to_owned();
        Channel(
            text(khz),
            text(used),
            String::new(),
            text(sector),
            String::new(),
            String::new(),
        )
    };
    list(&rows.iter().map(channel).collect::<Vec<_>>())
}

fn lines(list: &[AirportFrequency]) -> Vec<(&str, u32)> {
    let line = |line: &'_ AirportFrequency| line.khz;
    list.iter().map(|l| (l.service.as_str(), line(l))).collect()
}

#[test]
fn every_use_has_the_word_a_pilot_looks_for() {
    for (used, words) in [
        ("LCL/P", &["Tower"][..]),
        ("LCL/P IC", &["Tower"]),
        ("GND/S", &["Ground"]),
        ("CD/P", &["Clearance"]),
        ("CD PRE TAXI CLNC", &["Pre-Taxi"]),
        ("ATIS", &["ATIS"]),
        ("D-ATIS", &["ATIS"]),
        ("ILG ASOS", &["ASOS"]),
        ("BDG AWOS-3PT", &["AWOS"]),
        ("APCH/P DEP/P IC", &["Approach", "Departure"]),
        ("APCH/S", &["Approach"]),
        ("ARR", &["Arrival"]),
        ("DEP/P", &["Departure"]),
        ("CLASS B", &["Class B"]),
        ("CLASS C/S", &["Class C"]),
        ("TRSA", &["TRSA"]),
        ("RAMP CTL", &["Ramp"]),
        ("PRM", &["Radar"]),
        ("ASR/PAR", &["Radar"]),
        ("HEL OPS", &["Helicopter"]),
        ("UNICOM", &["Unicom"]),
        ("COTTONWOOD RCO", &["Other"]),
        ("EMERG", &["Other"]),
        ("GND METERING", &["Other"]),
        ("ARLFT STAR", &["Arrival"]),
        ("PHILADELPHIA DP", &["Departure"]),
    ] {
        let list = listed(&[("124.350", used, "")]);
        let found: Vec<&str> = list.iter().map(|line| line.service.as_str()).collect();
        assert_eq!(found, words, "{used}");
        // A word that covers several things is told more of.
        let is_vague = matches!(words, ["Other" | "Radar" | "Helicopter"]);
        assert!(!is_vague || !list[0].notes.is_empty(), "{used}");
    }
}

#[test]
fn the_common_frequency_is_that_of_the_service_it_is_shared_with() {
    let of = |rows: &[(&str, &str, &str)]| {
        let list = listed(rows);
        let common = |line: &&AirportFrequency| line.notes.iter().any(|n| n.contains("Common"));
        let found: Vec<_> = list.iter().filter(common).cloned().collect();
        assert_eq!(found.len(), 1, "{rows:?}");
        (found[0].service.clone(), list.len())
    };
    let expected = |word: &str, count| (word.to_owned(), count);
    assert_eq!(
        of(&[("126.0", "CTAF", ""), ("126.0", "LCL/P", "")]),
        expected("Tower", 1)
    );
    assert_eq!(
        of(&[("123.3", "CTAF", ""), ("123.3", "UNICOM", "")]),
        expected("Unicom", 1)
    );
    assert_eq!(of(&[("122.9", "CTAF", "")]), expected("Multicom", 1));
    assert_eq!(of(&[("122.8", "CTAF", "")]), expected("Unicom", 1));
    assert_eq!(of(&[("123.6", "CTAF", "")]), expected("Other", 1));
}

#[test]
fn the_sectors_of_a_service_are_told_on_its_one_line() {
    let list = listed(&[
        ("119.75", "CLASS B", "SE RWY 09"),
        ("119.75", "CLASS B", "SW RWY 27"),
        ("119.75", "DEP/P", "090-269"),
        ("119.75", "PHILADELPHIA DP", "SOUTH"),
        ("133.875", "JIIMS STAR", ""),
        ("134.0", "WATERBORO RCAG", "HIGH"),
        ("135.5", "WATERBORO RCAG", "LOW"),
        ("118.5", "LCL/P", ""),
        ("133.4", "D-ATIS", "ARR"),
    ]);
    // On the ground first, then in the air; no line for a procedure whose frequency is
    // that of a service, nor for a sector above the airport's traffic.
    let expected = [
        ("ATIS", 133_400),
        ("Tower", 118_500),
        ("Arrival", 133_875),
        ("Departure", 119_750),
        ("Class B", 119_750),
        ("Center", 135_500),
    ];
    assert_eq!(lines(&list), expected);
    assert_eq!(list[4].notes, ["Sector: SE RWY 09", "Sector: SW RWY 27"]);
}

#[test]
fn a_frequency_received_only_there_is_talked_on_only_here() {
    let rows = [
        ("122.1R", "GALENA RCO", ""),
        ("122.2T", "GALENA RCO", ""),
        ("122.3", "GALENA RCO", ""),
        ("126.975", "ATIS", ""),
        ("113.7", "D-ATIS", ""),
        ("37X", "TACAN", ""),
    ];
    let list = listed(&rows);
    let usable: Vec<_> = list.iter().map(|line| (line.khz, line.usable)).collect();
    use FrequencyUse::{ReceiveOnly, TalkAndListen, TransmitOnly};
    let expected = [
        (126_975, ReceiveOnly),
        (113_700, ReceiveOnly),
        (122_100, TransmitOnly),
        (122_200, ReceiveOnly),
        (122_300, TalkAndListen),
    ];
    assert_eq!(usable, expected);
}

#[test]
fn a_landing_aid_has_its_runway_its_identifier_and_its_course() {
    let aids = r#"[["27","MIV","LG","",108.95,274.6],["09L","VII","LD","I",110.3,99.5],
["18","XYZ","SF","",111.7,null],["10","IBM","LS","III",110.9,100.0],["01","AAA","DD","",109.5,8.0]]"#;
    let aids = serde_json::from_str::<Vec<super::Localizer>>(aids).unwrap();
    let list = landing_aids(&aids);
    let expected = [
        ("ILS 09L", 110_300),
        ("ILS 10", 110_900),
        ("LOC 01", 109_500),
        ("LOC 18", 111_700),
        ("LOC 27", 108_950),
    ];
    assert_eq!(lines(&list), expected);
    assert!(list.iter().all(|l| l.usable == FrequencyUse::Navigate));
    let told = [
        "Identifier: VII",
        "Course: 100\u{b0}",
        "Category: I",
        "With distance measuring",
    ];
    assert_eq!(list[0].notes, told);
    assert_eq!(list[3].notes.first().unwrap(), "Identifier: XYZ");
    assert_eq!(list[3].notes.len(), 2);
}

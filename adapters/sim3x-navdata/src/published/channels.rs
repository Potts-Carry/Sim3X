//! The radio channels and the landing aids of an airport, from the FAA's tables.
//!
//! The FAA has a row for every use of a frequency, in its own short words; a frequency list
//! has a line for every service in words of its own. A service with several sectors is one
//! line, and the sectors are told beside it.

#[cfg(test)]
mod tests;

use serde::Deserialize;
use sim3x_avionics::navdata::{AirportFrequency, COMMON_TRAFFIC, FrequencyUse};

use super::khz;

/// The hours of a facility that never closes.
const CONTINUOUS: &str = "24";
/// Above these are the frequencies of voice radio, below them those of landing aids and
/// ranges.
const VOICE_KHZ: u32 = 118_000;
/// Frequency, use, call sign, sector, hours and remark. A frequency that ends with R is
/// only received there, one with T only sent.
#[derive(Clone, Deserialize)]
pub(super) struct Channel(String, String, String, String, String, String);

/// Runway end, identifier, system, category, megahertz and magnetic course.
#[derive(Clone, Deserialize)]
pub(super) struct Localizer(String, String, String, String, f64, Option<f64>);

/// The word a frequency list has for the common frequency of an airport without a tower,
/// which has none of its own: aeronautical advisory stations have some frequencies and
/// traffic without a station others.
pub(crate) const fn common(khz: u32) -> &'static str {
    match khz {
        122_750 | 122_850 | 122_900 | 122_925 => "Multicom",
        122_700 | 122_725 | 122_800 | 122_950 | 122_975 | 123_000 | 123_050 | 123_075 => "Unicom",
        _ => "Other",
    }
}

/// The services a use of a frequency is, and what is to be told of it where the word alone
/// does not say enough.
fn services(used: &str) -> (Vec<&'static str>, Option<String>) {
    let mut words = used.split([' ', '/']);
    let first = words.next().unwrap_or_default();
    let has = |word: &str| used.split([' ', '/']).any(|part| part == word);
    let named = |services: &[&'static str]| (services.to_vec(), None);
    if used.ends_with(" STAR") {
        return (vec!["Arrival"], Some(format!("Arrival: {used}")));
    }
    if used.ends_with(" DP") {
        return (vec!["Departure"], Some(format!("Departure: {used}")));
    }
    if used.ends_with(" RCO") {
        return (vec!["Other"], Some(format!("Flight service: {used}")));
    }
    if used.ends_with(" RCAG") {
        return (vec!["Center"], Some(format!("Site: {used}")));
    }
    match first {
        "UNICOM" => named(&["Unicom"]),
        "MULTICOM" => named(&["Multicom"]),
        "LCL" => named(&["Tower"]),
        "GND" if !has("METERING") => named(&["Ground"]),
        "CD" if has("PRE") => named(&["Pre-Taxi"]),
        "CD" => named(&["Clearance"]),
        "ATIS" | "D-ATIS" => named(&["ATIS"]),
        "APCH" if has("DEP") || has("DE") => named(&["Approach", "Departure"]),
        "APCH" => named(&["Approach"]),
        "ARR" => named(&["Arrival"]),
        "DEP" => named(&["Departure"]),
        "CLASS" if has("B") => named(&["Class B"]),
        "CLASS" if has("C") => named(&["Class C"]),
        "TRSA" => named(&["TRSA"]),
        "RAMP" => named(&["Ramp"]),
        "GATE" => named(&["Gate"]),
        "ASR" | "PAR" | "GCA" | "FINAL" | "PRM" | "RADAR" => {
            (vec!["Radar"], Some(format!("Use: {used}")))
        }
        "HEL" | "HELICOPTER" => (vec!["Helicopter"], Some(format!("Use: {used}"))),
        "EMERG" => (vec!["Other"], Some("Emergency".to_owned())),
        _ if has("ASOS") => named(&["ASOS"]),
        _ if used.contains(" AWOS") => (vec!["AWOS"], Some(format!("Station: {used}"))),
        _ => (vec!["Other"], Some(format!("Use: {used}"))),
    }
}

/// Where a service stands in the list: first what a pilot hears and says on the ground.
fn rank(service: &str) -> usize {
    const ORDER: [&str; 21] = [
        "ATIS",
        "ASOS",
        "AWOS",
        "Clearance",
        "Pre-Taxi",
        "Gate",
        "Ramp",
        "Ground",
        "Tower",
        "Unicom",
        "Multicom",
        "Approach",
        "Arrival",
        "Departure",
        "Class B",
        "Class C",
        "TRSA",
        "Radar",
        "Center",
        "Helicopter",
        "Other",
    ];
    let place = ORDER.iter().position(|named| *named == service);
    place.unwrap_or(ORDER.len())
}

/// The kilohertz of a published frequency and what a pilot can do on it.
fn tuned(published: &str) -> Option<(u32, FrequencyUse)> {
    let (number, usable) = if let Some(number) = published.strip_suffix('R') {
        (number, FrequencyUse::TransmitOnly)
    } else if let Some(number) = published.strip_suffix('T') {
        (number, FrequencyUse::ReceiveOnly)
    } else {
        (published, FrequencyUse::TalkAndListen)
    };
    Some((khz(number.parse().ok()?), usable))
}

fn told(what: &str, words: &str) -> Option<String> {
    let words = words.trim();
    (!words.is_empty()).then(|| format!("{what}: {words}"))
}

/// Whether a use is a departure or an arrival that the frequency is printed on.
fn is_procedure(used: &str) -> bool {
    used.ends_with(" STAR") || used.ends_with(" DP")
}

/// The frequency list of an airport: a line for each service on each frequency.
pub(super) fn list(channels: &[Channel]) -> Vec<AirportFrequency> {
    let mut list: Vec<AirportFrequency> = Vec::new();
    for Channel(published, used, call, sector, hours, remark) in channels {
        let Some((khz, usable)) = tuned(published) else {
            continue;
        };
        let mut others = channels.iter().filter(|other| other.0 == *published);
        // A procedure is flown on the frequency of a service that is listed itself, and the
        // high sectors of a centre are of no use at an airport.
        let known = is_procedure(used) && others.any(|other| !is_procedure(&other.1));
        if known || used.ends_with(" RCAG") && !sector.contains("LOW") {
            continue;
        }
        let (services, detail) = if used == "CTAF" {
            (
                vec![shared(channels, published, khz)],
                Some(COMMON_TRAFFIC.into()),
            )
        } else {
            services(used)
        };
        let hours_told = if hours == CONTINUOUS {
            "Continuous"
        } else {
            hours.as_str()
        };
        let notes = [
            told("Call Sign", call),
            told("Sector", sector),
            detail,
            told("Hours", hours_told),
            told("Remarks", remark),
        ];
        for service in services {
            let broadcast = matches!(service, "ATIS" | "ASOS" | "AWOS") || khz < VOICE_KHZ;
            let line = AirportFrequency {
                service: service.to_owned(),
                khz,
                usable: if broadcast {
                    FrequencyUse::ReceiveOnly
                } else {
                    usable
                },
                part_time: !hours.is_empty() && hours != CONTINUOUS,
                notes: notes.iter().flatten().cloned().collect(),
            };
            add(&mut list, line);
        }
    }
    list.sort_by_key(|line| (rank(&line.service), !line.is_common()));
    list
}

/// The service whose frequency traffic without a tower talks on.
fn shared(channels: &[Channel], published: &str, khz: u32) -> &'static str {
    let used = |by: &str| {
        let mut others = channels.iter();
        others.any(|other| other.0 == published && other.1.starts_with(by))
    };
    if used("LCL") {
        "Tower"
    } else if used("UNICOM") {
        "Unicom"
    } else {
        common(khz)
    }
}

/// Adds a line, or what it tells to the line of the same service on the same frequency.
fn add(list: &mut Vec<AirportFrequency>, line: AirportFrequency) {
    let same = |known: &&mut AirportFrequency| {
        known.service == line.service && known.khz == line.khz && known.usable == line.usable
    };
    let Some(known) = list.iter_mut().find(same) else {
        list.push(line);
        return;
    };
    known.part_time |= line.part_time;
    for note in line.notes {
        if !known.notes.contains(&note) {
            known.notes.push(note);
        }
    }
}

/// The lines of the landing aids, by their runways.
pub(super) fn landing_aids(aids: &[Localizer]) -> Vec<AirportFrequency> {
    let mut lines: Vec<AirportFrequency> = aids.iter().map(landing_aid).collect();
    lines.sort_by(|a, b| a.service.cmp(&b.service));
    lines
}

fn landing_aid(
    Localizer(end, ident, system, category, mhz, course): &Localizer,
) -> AirportFrequency {
    let (service, kind) = match system.as_str() {
        "LS" => ("ILS", None),
        "LD" => ("ILS", Some("With distance measuring")),
        "LE" => ("LOC", Some("With distance measuring")),
        "LG" => ("LOC", Some("With a glide slope")),
        "LA" => ("LOC", Some("Directional aid, offset from the runway")),
        "DD" => (
            "LOC",
            Some("Directional aid, offset from the runway, with distance measuring"),
        ),
        "SF" | "SD" => ("LOC", Some("Simplified directional facility")),
        _ => ("LOC", None),
    };
    let course = course.map(|course| format!("Course: {course:03.0}\u{b0}"));
    let notes = [
        told("Identifier", ident),
        course,
        told("Category", category),
        kind.map(str::to_owned),
    ];
    AirportFrequency {
        service: format!("{service} {end}"),
        khz: khz(*mhz),
        usable: FrequencyUse::Navigate,
        part_time: false,
        notes: notes.into_iter().flatten().collect(),
    }
}

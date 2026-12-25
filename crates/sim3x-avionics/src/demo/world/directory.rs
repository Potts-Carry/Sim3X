//! The entry of the demonstration's airport in a directory.

use alloc::borrow::ToOwned;
use alloc::vec;

use crate::navdata::{AirportService, DirectoryEntry};

const FACTS: [(&str, &str); 11] = [
    ("Control Tower Hours", "0700-2100"),
    ("Facility Hours", "24"),
    (
        "Noise Abatement",
        "RWY 27 DEPS MNTN RWY HDG UNTIL 1000 FT AGL TO REMAIN CLEAR OF THE HOUSING AREA NORTHWEST.",
    ),
    ("Obstructions", "BIRDS AND DEER ON AND INVOF ARPT."),
    ("Pattern Altitudes", "1050 MSL (1000 AGL)"),
    (
        "Runways",
        "09-27 6076 x 100, asphalt in good condition, medium intensity lights dusk-dawn, trees \
         ry 09 40 ft high 1200 ft from runway\n\
         18-36 2100 x 60, turf in fair condition",
    ),
    (
        "Lighting",
        "WHEN ATCT CLSD ACTVT MIRL RWY 09/27; REIL RWY 09 - CTAF.",
    ),
    (
        "Fuel",
        "100LL, A\n100LL SELF-SERVICE 24 HRS WITH CREDIT CARD.",
    ),
    (
        "Services",
        "pilot instruction, aircraft rental, tie-downs, hangars, major airframe repair",
    ),
    ("Landing Fee", "Yes\nLNDG FEE FOR ACFT OVER 12500 LBS."),
    (
        "Remarks",
        "RESTAURANT ON ARPT.\n\
         COURTESY CAR AVBL.\n\
         TWY A2 NOT AVBL FOR ACFT WITH WINGSPAN MORE THAN 79 FT.\n\
         ULTRALIGHT ACT INVOF ARPT ON WEEKENDS.\n\
         TIE-DOWNS FOR TRAN ACFT ARE ON THE EAST END OF THE RAMP.\n\
         GLIDERS USE RWY 18-36 WITH LEFT TRAFFIC WHEN THE WIND IS FROM THE SOUTH.\n\
         MOWING NEXT TO THE RWYS FROM APR TO OCT.\n\
         FOR CD WHEN ATCT CLSD CTC APCH.",
    ),
];

/// What a directory says of the airport.
pub(super) fn entry() -> DirectoryEntry {
    let facts = FACTS.map(|(heading, text)| (heading.to_owned(), text.to_owned()));
    DirectoryEntry {
        name: "TEST MUNI".to_owned(),
        services: vec![
            AirportService::Restaurant,
            AirportService::SelfServeFuel,
            AirportService::CourtesyCar,
        ],
        facts: facts.to_vec(),
    }
}

//! The words that the guide's figures show, at the heights measured there.
//!
//! The figures that are printed at the size of the screen are read directly; of the others
//! the letters of the tabs and of the bars, which are known from those, give the scale. Each
//! height is the one of the table that is nearest to what was read.

use sim_glass::{Faces, FlightCaps, PageCaps};

use super::super::album::SHOTS;
use super::super::crew::Crew;
use super::{Lettered, lettered};
use crate::unit::data_bar;

/// A picture of the album, and words in it with their heights and the guide's page.
type Figure = (&'static str, &'static str, &'static [(&'static str, f32)]);

const FIGURES: &[Figure] = &[
    (
        "23-plan",
        "169",
        &[
            ("VPBRG", PageCaps::VALUE),
            ("RIVER BRIDGE", PageCaps::ROW),
            ("112", PageCaps::TITLE),
            ("DTK", PageCaps::ROW),
            ("VNAV ETE", PageCaps::LABEL),
            ("Total", PageCaps::ROW),
        ],
    ),
    (
        "22-waypoint-tab-0",
        "153",
        &[
            ("KTST", PageCaps::TITLE),
            ("KTST POINT", PageCaps::LABEL),
            ("Public Airport", PageCaps::LABEL),
            ("50ft MSL", PageCaps::LABEL),
            ("Avgas, Jet Fuel", PageCaps::LABEL),
            ("Runway", PageCaps::ROW),
            ("Brg", PageCaps::LABEL),
            ("093", PageCaps::LABEL),
        ],
    ),
    (
        "22-waypoint-tab-2",
        "154",
        &[
            ("Runway 09-27", PageCaps::ROW),
            ("Hard Surface", PageCaps::LABEL),
            ("6076 x 100ft", PageCaps::LABEL),
            ("Wind", PageCaps::LABEL),
        ],
    ),
    (
        "26-traffic-chosen",
        "246",
        &[
            ("HDG UP", PageCaps::LABEL),
            ("CR:", PageCaps::LABEL),
            ("-05", PageCaps::LABEL),
        ],
    ),
    (
        "25-terrain",
        "218",
        &[
            ("Scale", PageCaps::SMALL),
            ("-100", PageCaps::UNIT),
            ("2000", PageCaps::SMALL),
            ("Terrain", PageCaps::ROW),
        ],
    ),
    (
        "24-legend-radar",
        "195",
        &[
            ("Weather Legend", PageCaps::TITLE),
            ("Radar", PageCaps::ROW),
            ("No Radar Coverage", PageCaps::ROW),
            ("Heavy", PageCaps::LABEL),
        ],
    ),
    (
        "24-map-weather",
        "142",
        &[("FIS-B", PageCaps::SMALL), ("30", PageCaps::LABEL)],
    ),
    (
        "25-terrain-hills-warning",
        "221",
        &[("TERRAIN", FlightCaps::LABEL)],
    ),
    (
        "06-afcs-trim-down",
        "348",
        &[("TRIM DOWN", FlightCaps::VALUE)],
    ),
    (
        "43-tune-com-typed",
        "99",
        &[
            ("Standby Frequency", PageCaps::LABEL),
            ("Squelch", PageCaps::ROW),
            ("Monitor", PageCaps::ROW),
            ("Find", PageCaps::SMALL),
            ("Enter", PageCaps::SMALL),
        ],
    ),
    (
        "43-transponder",
        "131",
        &[
            ("VFR", PageCaps::ROW),
            ("1200", PageCaps::DIALLED),
            ("ALT", PageCaps::ROW),
            ("Mode", PageCaps::LABEL),
            ("Flight ID", PageCaps::LABEL),
        ],
    ),
    (
        "43-select-radio",
        "105",
        &[
            ("Select COM Radio", PageCaps::TITLE),
            ("KTST  TWR", PageCaps::TITLE),
            ("COM 1", PageCaps::ROW),
        ],
    ),
    (
        "43-audio-0",
        "110",
        &[
            ("COM Radios", PageCaps::LABEL),
            ("COM 1", PageCaps::ROW),
            ("Back", PageCaps::SMALL),
        ],
    ),
    (
        "46-feature-airway-low",
        "152",
        &[
            ("V12", PageCaps::TITLE),
            ("MEA", PageCaps::TITLE),
            ("2000ft", PageCaps::TITLE),
            ("TSV", PageCaps::TITLE),
        ],
    ),
    (
        "40-select-page",
        "28",
        &[
            ("Select Page", PageCaps::TITLE),
            ("Weather", PageCaps::LABEL),
            ("Traffic", PageCaps::LABEL),
        ],
    ),
    (
        "41-menu-map",
        "363",
        &[("MENU", PageCaps::UNIT), ("for Main Menu", PageCaps::ROW)],
    ),
    (
        "40-data-link",
        "283",
        &[
            ("Status", PageCaps::LABEL),
            ("METARs", PageCaps::LABEL),
            ("-00:12", PageCaps::LABEL),
        ],
    ),
    (
        "52-balance",
        "369",
        &[
            ("Loading - Weight vs CG", PageCaps::TITLE),
            ("Weight", PageCaps::ROW),
            ("Normal Category", PageCaps::LABEL),
            ("Aircraft Empty", PageCaps::ROW),
            ("Arm 39.90", PageCaps::ROW),
            ("Station", PageCaps::TITLE),
        ],
    ),
    (
        "47-databases",
        "381",
        &[
            ("Terrain", PageCaps::LABEL),
            ("Other System Information", PageCaps::LABEL),
        ],
    ),
    (
        "51-track-log",
        "364",
        &[
            ("Active Track Memory Used", PageCaps::ROW),
            ("BAY TOUR", PageCaps::TITLE),
            (" Points", PageCaps::TITLE),
        ],
    ),
    (
        "47-flight-log",
        "360",
        &[("0.0", PageCaps::TITLE), (" Hours", PageCaps::LABEL)],
    ),
    (
        "50-flight-map-under-way",
        "360",
        &[("Date", PageCaps::ROW), ("Current Flight", PageCaps::ROW)],
    ),
    (
        "06-afcs-altitude-hold-with-its-reference",
        "308",
        &[
            ("AP", FlightCaps::VALUE),
            ("ALT", FlightCaps::VALUE),
            ("3000", FlightCaps::LABEL),
        ],
    ),
];

/// The words of `figure` that are missing, or lettered otherwise only.
fn amiss((name, page, words): &Figure) -> Vec<String> {
    let mut shots = SHOTS.iter().flat_map(|shots| shots.iter());
    let (_, act) = shots.find(|(shot, _)| shot == name).unwrap();
    let mut crew = Crew::aboard();
    act(&mut crew);
    crew.look();
    let shown = lettered(&Faces::load().unwrap(), crew.frame());
    let mut amiss = Vec::new();
    for (text, height) in *words {
        // The bar along the top has some of the words too.
        let below = |word: &&Lettered| word.over.is_some_and(|over| over.y > data_bar::HEIGHT);
        let heights = shown.iter().filter(|word| word.text == *text).filter(below);
        let heights: Vec<f32> = heights.map(|word| word.height).collect();
        if !heights.contains(height) {
            amiss.push(format!(
                "{text} in {name}: {heights:?}, page {page} {height}"
            ));
        }
    }
    amiss
}

#[test]
fn the_words_of_the_figures_have_the_heights_measured_there() {
    let amiss = std::thread::scope(|scope| {
        let parts = FIGURES.iter().map(|figure| scope.spawn(|| amiss(figure)));
        let parts: Vec<_> = parts.collect();
        let parts = parts.into_iter().flat_map(|part| part.join().unwrap());
        parts.collect::<Vec<String>>()
    });
    assert!(amiss.is_empty(), "{amiss:#?}");
}

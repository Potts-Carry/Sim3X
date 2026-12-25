//! Every word has one of the heights of the table.

use std::collections::BTreeMap;

use sim_glass::{FaceId, Faces};

use super::super::album::{SHOTS, Shot};
use super::super::crew::Crew;
use super::{Lettered, lettered};

/// Heights that are not in the table and still occur, in hundredths of a pixel. The files
/// that letter with them are those `scripts/check-lettering.sh` waits for. An entry that no
/// longer occurs has to go, so the list only becomes shorter.
const WAITING: [(FaceId, &[u32]); 4] = [
    (
        FaceId::Bold,
        &[
            600, 700, 750, 754, 757, 801, 805, 850, 861, 870, 900, 950, 1_000, 1_050, 1_059, 1_100,
            1_150, 1_200, 1_250, 1_300, 1_350, 1_383, 1_400, 1_500, 1_700, 2_000,
        ],
    ),
    (
        FaceId::Regular,
        &[1_000, 1_050, 1_100, 1_150, 1_200, 1_250, 1_300, 1_400],
    ),
    (
        FaceId::Condensed,
        &[827, 850, 900, 950, 1_000, 1_100, 1_150],
    ),
    (FaceId::Flight, &[850, 950, 1_050, 1_100]),
];

/// Letters that are part of a drawing and grow with it: those in the symbol of an airport or
/// a user's point, and the number on a runway.
const DRAWN: [&str; 4] = ["R", "U", "H", "09"];

fn hundredths(height: f32) -> u32 {
    (height * 100.0).round() as u32
}

/// The words of `shots` with a height that is not in the table, one of each height.
fn off_the_table(shots: &[Shot]) -> BTreeMap<(u8, u32), String> {
    let faces = Faces::load().unwrap();
    let mut off = BTreeMap::new();
    for (name, act) in shots {
        let mut crew = Crew::aboard();
        act(&mut crew);
        crew.look();
        for word in lettered(&faces, crew.frame()) {
            let Lettered {
                text, face, height, ..
            } = word;
            if !face.caps().contains(&height) {
                let kind = (face as u8, hundredths(height));
                off.entry(kind)
                    .or_insert_with(|| format!("{text} in {name}"));
            }
        }
    }
    off
}

#[test]
fn every_word_has_a_height_of_the_table() {
    let mut off = std::thread::scope(|scope| {
        let parts = SHOTS.iter().flat_map(|shots| shots.chunks(24));
        let parts: Vec<_> = parts
            .map(|shots| scope.spawn(|| off_the_table(shots)))
            .collect();
        let parts = parts.into_iter().map(|part| part.join().unwrap());
        parts.fold(BTreeMap::new(), |mut all, part| {
            all.extend(part);
            all
        })
    });
    let waiting = WAITING.iter().flat_map(|(face, heights)| {
        let heights = heights.iter();
        heights.map(|height| (*face as u8, *height))
    });
    let gone: Vec<_> = waiting.filter(|kind| off.remove(kind).is_none()).collect();
    let words = |text: &String| {
        DRAWN
            .iter()
            .any(|drawn| text.starts_with(&format!("{drawn} in ")))
    };
    off.retain(|(face, _), text| *face != FaceId::Bold as u8 || !words(text));
    assert!(off.is_empty(), "not in the table: {off:#?}");
    assert!(gone.is_empty(), "nothing has these any more: {gone:?}");
}

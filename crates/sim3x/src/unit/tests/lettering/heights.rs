//! Every word has one of the heights of the table.

use std::collections::BTreeMap;

use sim_glass::{FaceId, Faces};

use super::super::album::{SHOTS, Shot};
use super::super::crew::Crew;
use super::{Lettered, lettered};

/// Letters that are part of a drawing and grow with it: those in the symbol of an airport or
/// a user's point, the number on a runway, and what the signs of the traffic page and of the
/// flight service stations have in them.
const DRAWN: [&str; 6] = ["R", "U", "H", "09", "+20", "?"];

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
            let drawn = face == FaceId::Bold && DRAWN.contains(&text.as_str());
            if !drawn && !face.caps().contains(&height) {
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
    let off = std::thread::scope(|scope| {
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
    assert!(off.is_empty(), "not in the table: {off:#?}");
}

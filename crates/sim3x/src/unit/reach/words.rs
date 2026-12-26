//! What is lettered on the screen.

use indicate_instrument_scene::{Cmd, SceneCmds};
use sim_glass::{Point, UnitFrame, is_rim, pt};

/// Some lettering.
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    /// What it says.
    pub text: String,
    /// The place it is anchored at, in the screen's own pixels.
    pub at: Point,
}

/// Where the coordinates of a scene are, and how far they are turned, radians.
#[derive(Debug, Clone, Copy)]
struct Pen {
    origin: Point,
    turned: f32,
    is_rim: bool,
}

impl Pen {
    fn place(&self, x: f32, y: f32) -> Point {
        let (sin, cos) = self.turned.sin_cos();
        let origin = self.origin;
        pt(origin.x + x * cos - y * sin, origin.y + x * sin + y * cos)
    }
}

/// Everything lettered on `frame`, in the order it is drawn.
#[must_use]
pub fn words(frame: &UnitFrame) -> Vec<Word> {
    let mut words = Vec::new();
    for slot in frame.sheets.iter().flat_map(|sheet| &sheet.scenes) {
        read(&slot.scene, &mut words);
    }
    words
}

fn read(scene: &[u8], words: &mut Vec<Word>) {
    let mut pen = Pen {
        origin: pt(0.0, 0.0),
        turned: 0.0,
        is_rim: false,
    };
    let mut saved = Vec::new();
    // A scene that cannot be read is not drawn either.
    for command in SceneCmds::new(scene).into_iter().flatten() {
        match command {
            Ok(Cmd::Save) => saved.push(pen),
            Ok(Cmd::Restore) => pen = saved.pop().unwrap_or(pen),
            Ok(Cmd::Translate { x, y }) => pen.origin = pen.place(x, y),
            Ok(Cmd::Rotate { radians }) => pen.turned += radians,
            Ok(Cmd::Font { slot }) => pen.is_rim = is_rim(slot),
            // The rim of a word is the same word beneath it.
            Ok(Cmd::Text { x, y, text, .. }) if !pen.is_rim => words.push(Word {
                text: text.to_owned(),
                at: pen.place(x, y),
            }),
            Ok(_) => {}
            Err(_) => return,
        }
    }
}

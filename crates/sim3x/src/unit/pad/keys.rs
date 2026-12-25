//! Keys that carry a sign over their name.

use sim_glass::{ButtonLook, Canvas, Point, Rect, Rgba8, Theme, Ui, pt};

use super::super::act::Act;

/// The arrow that leads back, and the cross that throws away what was typed.
const BLUE: Rgba8 = Rgba8::rgb(88, 188, 230);
const PALE: Rgba8 = Rgba8::rgb(206, 226, 236);
/// Size of the names.
const NAME: f32 = 10.0;

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Find,
    Backspace,
    Back,
    Cancel,
    Transfer,
    Enter,
    Play,
}

impl Sign {
    const fn name(self) -> &'static str {
        match self {
            Self::Find => "Find",
            Self::Backspace => "Backspace",
            Self::Back => "Back",
            Self::Cancel => "Cancel",
            Self::Transfer => "XFER",
            Self::Enter => "Enter",
            Self::Play => "Play",
        }
    }
}

/// Draws a key: its sign, and its name under it.
pub(crate) fn key(ui: &mut Ui<'_, '_, Act>, cell: Rect, sign: Sign, act: Act) {
    let look = ButtonLook::default().focused(sign == Sign::Enter);
    ui.button(cell, "", look, act);
    let (upper, lower) = cell.inset(3.0).split_bottom(NAME + 5.0);
    ui.canvas
        .text(lower.centre(), look.text.sized(NAME), sign.name());
    draw(ui.canvas, upper.centre(), sign);
}

fn draw(c: &mut Canvas<'_>, at: Point, sign: Sign) {
    let to = |x: f32, y: f32| pt(at.x + x, at.y + y);
    match sign {
        Sign::Find => {
            c.ring(to(4.0, -2.0), 7.5, 2.0, PALE);
            c.line(to(-2.0, 3.0), to(-13.0, 9.0), 3.0, BLUE);
        }
        Sign::Backspace => {
            let head = [to(-6.0, 1.0), to(5.0, -6.0), to(5.0, 8.0)];
            c.polygon(&head, PALE);
        }
        Sign::Back => turned(c, at),
        Sign::Cancel => {
            turned(c, pt(at.x, at.y - 3.0));
            for lean in [-5.0, 5.0] {
                c.line(to(-lean, 1.0), to(lean, 11.0), 3.0, Theme::CYAN);
            }
        }
        Sign::Transfer => {
            for side in [-1.0, 1.0] {
                let head = [
                    to(side * 16.0, 0.0),
                    to(side * 4.0, -9.0),
                    to(side * 4.0, 9.0),
                ];
                c.polygon(&head, PALE);
            }
            c.line(to(-6.0, 0.0), to(6.0, 0.0), 4.0, PALE);
        }
        Sign::Enter => {
            let stem = [to(16.0, -7.0), to(16.0, 3.0), to(-8.0, 3.0)];
            c.path(&stem, 3.0, PALE);
            let head = [to(-17.0, 3.0), to(-6.0, -2.0), to(-6.0, 8.0)];
            c.polygon(&head, PALE);
        }
        Sign::Play => {
            let head = [to(9.0, 1.0), to(-8.0, -8.0), to(-8.0, 10.0)];
            c.polygon(&head, BLUE);
        }
    }
}

/// An arrow that turns back to the left.
fn turned(c: &mut Canvas<'_>, at: Point) {
    let way = [
        pt(at.x + 6.0, at.y + 9.0),
        pt(at.x + 11.0, at.y + 3.0),
        pt(at.x + 7.0, at.y - 4.0),
        pt(at.x - 4.0, at.y - 4.0),
    ];
    c.path(&way, 4.0, BLUE);
    let head = [
        pt(at.x - 14.0, at.y - 4.0),
        pt(at.x - 3.0, at.y - 11.0),
        pt(at.x - 3.0, at.y + 3.0),
    ];
    c.polygon(&head, BLUE);
}

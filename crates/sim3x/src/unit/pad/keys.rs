//! Keys that carry a sign over their name.

use sim_glass::{ButtonLook, Canvas, PageCaps, Point, Rect, Rgba8, Ui, pt};

use super::super::act::Act;

/// The arrow that leads back.
const BLUE: Rgba8 = Rgba8::rgb(88, 188, 230);
const PALE: Rgba8 = Rgba8::rgb(206, 226, 236);
/// The cross that throws away what was typed.
const CROSS: Rgba8 = Rgba8::rgb(112, 104, 190);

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
    let middle = cell.centre();
    let foot = pt(middle.x, cell.bottom() - 11.8);
    let style = look.text.sized(PageCaps::SMALL);
    ui.canvas.text(foot, style, sign.name());
    // A low key has less room above its name.
    draw(ui.canvas, middle, ((cell.h - 20.0) / 46.0).min(1.0), sign);
}

/// Draws `sign` on the key that has its middle `at`, `scale` times as large as on the keys
/// of the figures.
fn draw(c: &mut Canvas<'_>, at: Point, scale: f32, sign: Sign) {
    let to = |x: f32, y: f32| pt(at.x + x * scale, at.y + y * scale);
    match sign {
        Sign::Find => {
            c.line(to(-2.5, -3.0), to(-17.0, 4.0), 5.0, PALE);
            c.ring(to(6.8, -8.0), 11.8, 2.4, PALE);
        }
        Sign::Backspace => {
            c.line(to(-10.0, -6.6), to(21.0, -6.6), 5.0, PALE);
            let head = [to(-22.0, -6.6), to(-8.5, -12.4), to(-8.5, -0.8)];
            c.polygon(&head, PALE);
        }
        Sign::Back => {
            let way = [
                to(-8.0, -12.5),
                to(4.0, -15.5),
                to(15.0, -12.0),
                to(21.0, -4.0),
                to(16.0, 3.5),
                to(0.0, 7.0),
            ];
            c.path(&way, 7.0 * scale, BLUE);
            let head = [to(-24.0, -7.0), to(-11.0, -22.0), to(-3.5, -6.5)];
            c.polygon(&head, BLUE);
        }
        Sign::Cancel => {
            let way = [
                to(-9.0, -13.0),
                to(-1.0, -17.0),
                to(8.0, -14.5),
                to(12.5, -9.0),
                to(8.0, -5.5),
            ];
            c.path(&way, 4.5, BLUE);
            let head = [to(-15.0, -12.4), to(-7.5, -21.0), to(-5.0, -12.0)];
            c.polygon(&head, BLUE);
            for lean in [-7.5, 7.5] {
                c.line(to(-1.0 - lean, -8.0), to(-1.0 + lean, 7.0), 5.0, CROSS);
            }
        }
        Sign::Transfer => {
            for side in [-1.0, 1.0] {
                let head = [
                    to(side * 30.0, -5.5),
                    to(side * 7.0, -23.0),
                    to(side * 7.0, 12.0),
                ];
                c.polygon(&head, PALE);
            }
            c.line(to(-8.0, -5.5), to(8.0, -5.5), 7.0, PALE);
        }
        Sign::Enter => {
            let stem = [to(28.0, -17.0), to(28.0, -2.0), to(-18.0, -2.0)];
            c.path(&stem, 4.3, PALE);
            let head = [to(-30.5, -2.0), to(-17.0, -7.5), to(-17.0, 3.5)];
            c.polygon(&head, PALE);
        }
        Sign::Play => {
            let head = [to(12.5, -7.5), to(-16.0, -21.5), to(-16.0, 6.5)];
            c.polygon(&head, PALE);
        }
    }
}

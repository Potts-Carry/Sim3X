//! How the keys with a letter or a figure look.

use sim_glass::{ButtonLook, PageCaps, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::Suite;

use super::super::act::{Act, KeyCap};
use super::super::style::plain;

/// The rim of a round key, and the light on it from above.
const RIM: [Rgba8; 2] = [Rgba8::rgb(66, 70, 73), Rgba8::rgb(104, 108, 111)];
/// How much of a round key is its dome.
const DOME: f32 = 0.86;

/// A round key, as the figures of a keypad are.
pub(super) fn round_key(
    ui: &mut Ui<'_, '_, Act>,
    place: Rect,
    label: &str,
    size: f32,
    act: Option<Act>,
) {
    let centre = place.centre();
    let radius = place.w / 2.0;
    let dome = radius * DOME;
    if act.is_some() && ui.is_pressed(place) {
        ui.canvas.disc(centre, dome, Theme::LIT_BOTTOM);
        let light = [Theme::LIT_TOP, Theme::LIT_BOTTOM];
        ui.canvas.shine(centre, dome, 0.8, light);
    } else {
        let light = [Theme::BUTTON_TOP, Theme::BUTTON_BOTTOM];
        ui.canvas.shine(centre, dome, 0.42, light);
    }
    let [rim, lit] = RIM;
    ui.canvas.ring(centre, radius - 1.0, 2.0, rim);
    ui.canvas.arc(centre, radius - 1.0, [-0.8, 1.6], 2.0, lit);
    let letters = if act.is_some() {
        Theme::WHITE
    } else {
        Theme::DISABLED
    };
    ui.canvas.text(centre, plain(size, letters), label);
    if let Some(act) = act {
        ui.hit(place, act);
    }
}

/// The figures, the letters and the space of the keypad with letters.
pub(super) fn letter_keys(ui: &mut Ui<'_, '_, Act>, suite: &Suite, window: Rect) {
    /// From one key to the next.
    const ON: f32 = 53.5;
    const KEY: [f32; 2] = [49.5, 68.0];
    const SPACE: [f32; 2] = [102.0, 68.0];
    let typed = |letter: char| Act::Key(KeyCap::Type(letter));
    for (index, figure) in (0_u8..).zip("1234567890".chars()) {
        let middle = pt(window.x + 33.6 + f32::from(index) * ON, window.y + 166.4);
        let place = Rect::centred(middle, 50.0, 50.0);
        let act = Some(typed(figure));
        round_key(ui, place, &figure.to_string(), PageCaps::KEY, act);
    }
    let rows = if suite.settings.display.alphabetical_keys {
        ["ABCDEFGHIJ", "KLMNOPQRS", "TUVWXYZ"]
    } else {
        ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"]
    };
    let look = ButtonLook {
        text: plain(PageCaps::KEY, Theme::WHITE),
        ..ButtonLook::default()
    };
    let lines = [(9.0, 208.5), (36.0, 286.5), (63.0, 364.0)];
    for ((x, y), letters) in lines.into_iter().zip(rows) {
        for (index, letter) in (0_u8..).zip(letters.chars()) {
            let key = window.part([x + f32::from(index) * ON, y], KEY);
            ui.button(key, &letter.to_string(), look, typed(letter));
        }
    }
    let space = window.part([438.0, 364.0], SPACE);
    ui.button(space, "", look, typed(' '));
    let foot = pt(space.centre().x, space.y + 46.5);
    let sign = [(-9.0, -6.0), (-9.0, 0.0), (9.0, 0.0), (9.0, -6.0)];
    let sign = sign.map(|(x, y)| pt(foot.x + x, foot.y + y));
    ui.canvas.path(&sign, 3.5, Theme::WHITE);
}

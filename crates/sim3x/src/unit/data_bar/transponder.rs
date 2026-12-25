//! The transponder on the bar.

use sim_glass::{Lost, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::Suite;
use sim3x_avionics::command::{Command, RadioCommand};
use sim3x_avionics::sensed::units::TransponderFault;
use sim3x_avionics::suite::radios::Operation;

use super::super::act::{Act, Entry};
use super::super::style::bold;
use super::{halves, three_lines, two_lines};

/// Width of the button that makes the reply stand out.
const IDENT_W: f32 = 53.0;
/// How far the figures stand from the left of their part, and the letters from its right.
const EDGE: f32 = 7.0;

/// Draws the box.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, suite: &Suite, area: Rect) {
    let transponder = &suite.radios.transponder;
    let sensed = &suite.sensed;
    if sensed.units.transponder == Some(TransponderFault::Silent) {
        ui.hit(area, Act::Enter(Entry::Code));
        ui.canvas.lost(area.inset(-1.0), Lost::INSTRUMENT, |_| {});
        let name = bold(PageCaps::LABEL, Theme::YELLOW);
        let word = TransponderFault::Silent.message();
        ui.canvas.text(area.centre(), name, word);
        return;
    }
    let [code, ident] = halves(ui, area, area.w - IDENT_W);
    let trouble = match sensed.units.transponder {
        Some(fault) => Some(fault.message()),
        None if transponder.can_broadcast(sensed) => None,
        None => Some("NO ADSB"),
    };
    // What is wrong takes a line of its own, for which the others make room.
    let [y, line] = if trouble.is_some() {
        let [name, figures, _] = three_lines(area);
        [name, figures]
    } else {
        two_lines(area)
    };
    let named = if transponder.flight_id.is_empty() {
        ("NO ID", Theme::YELLOW)
    } else {
        (transponder.flight_id.as_str(), Theme::WHITE)
    };
    let (id, colour) = named;
    let at = pt(code.centre().x, y);
    ui.canvas
        .text_fitted(at, bold(PageCaps::LABEL, colour), code.w - 40.0, id);
    if transponder.replied() {
        let at = pt(code.right() - EDGE, y);
        let green = bold(PageCaps::SMALL, Theme::GREEN);
        ui.canvas.text(at, green.right(), "R");
    }
    let operation = transponder.operation(sensed.on_ground);
    let silent = operation == Operation::Standby;
    let colour = if silent { Theme::WHITE } else { Theme::GREEN };
    let shown = format!("{:04o}", transponder.code);
    let figures = bold(PageCaps::VALUE, colour);
    let wide = ui.canvas.width(figures, &shown);
    let left = pt(code.x + EDGE, line);
    ui.canvas.text(left, figures.left(), &shown);
    let at = pt(code.right() - EDGE, line);
    let letters = bold(PageCaps::LABEL, colour).right();
    let free = code.w - wide - EDGE * 3.0;
    ui.canvas.text_fitted(at, letters, free, operation.label());
    if let Some(trouble) = trouble {
        let [.., low] = three_lines(area);
        let at = pt(code.centre().x, low);
        let yellow = bold(PageCaps::SMALL, Theme::YELLOW);
        ui.canvas.text_fitted(at, yellow, code.w - 4.0, trouble);
    }
    ui.hit(code, Act::Enter(Entry::Code));

    let letters = if silent {
        Theme::DISABLED
    } else {
        Theme::WHITE
    };
    let middle = ident.centre().x;
    ui.canvas.text(
        pt(middle, area.y + 22.0),
        bold(PageCaps::LABEL, letters),
        "IDENT",
    );
    let lamp = Rect::centred(pt(middle, area.y + 47.0), 44.0, 6.5);
    let identing = transponder.ident_s > 0.0 && !silent;
    ui.lamp(lamp, identing);
    if !silent {
        ui.hit(ident, Act::Send(Command::Radio(RadioCommand::Ident)));
    }
}

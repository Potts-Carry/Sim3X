//! What is set on the panel for equipment FlightGear simulates.

use sim3x_avionics::Suite;
use sim3x_avionics::suite::radios::Operation;

use crate::protocol::line;

/// FlightGear lets the identification pulse last eighteen seconds from when the button goes
/// down, which is how long the avionics' own does. While more than this is left of theirs
/// the button is down, seconds.
const IDENT_FROM_S: f64 = 17.0;

/// The line that tunes FlightGear's radios as those of `suite` are, has its transponder
/// answer as the panel's does, and gives its altimeter the setting.
#[must_use]
pub fn settings(suite: &Suite) -> String {
    let (radios, sensed) = (&suite.radios, &suite.sensed);
    let mhz = |khz: u32| f64::from(khz) / 1_000.0;
    let mut values: Vec<f64> = radios
        .com
        .iter()
        .chain(&radios.nav)
        .flat_map(|radio| [mhz(radio.active_khz), mhz(radio.standby_khz)])
        .collect();
    let transponder = &radios.transponder;
    values.push(decimal(transponder.code));
    values.push(knob(transponder.answers_as(sensed)));
    let ident = transponder.ident_s > IDENT_FROM_S && !sensed.units.transponder_mute;
    values.push(f64::from(u8::from(ident)));
    values.push(suite.selections.baro_inhg);
    line(&values)
}

/// The position of FlightGear's mode knob, which has off before standby and a test after it.
const fn knob(operation: Operation) -> f64 {
    match operation {
        Operation::Standby => 1.0,
        Operation::Ground => 3.0,
        Operation::On => 4.0,
        Operation::Altitude => 5.0,
    }
}

/// The number whose decimal digits are the octal ones of `code`, which is how FlightGear
/// keeps a transponder code.
fn decimal(code: u16) -> f64 {
    let digit = |place: u32| f64::from((code >> (3 * place)) & 0o7) * 10_f64.powi(place as i32);
    (0..4).map(digit).sum()
}

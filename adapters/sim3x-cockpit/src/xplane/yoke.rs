//! The buttons on the yoke of X-Plane's aircraft, for the avionics beside it.
//!
//! X-Plane has a command for each and no dataref, so that a program outside never hears of
//! them. The plugin does, leaves them to X-Plane, and tells of them in a dataref of its own,
//! which comes to the avionics with all the others. No display has a part in that.

use std::time::{Duration, Instant};

/// The dataref of the plugin in which the buttons are told: the sum of [`Button::number`] of
/// those that are held. Without the plugin X-Plane says zero, as with none held.
pub const BUTTONS: &str = "sim3x/yoke/buttons";

/// A button is told for at least this long, though it was let go of sooner: the avionics hear
/// of it once a frame, and may miss one.
const TOLD: Duration = Duration::from_millis(300);

/// A button on the yoke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// The autopilot's disconnect.
    Disconnect,
    /// The trim switch, held for nose up.
    NoseUp,
    /// The trim switch, held for nose down.
    NoseDown,
    /// The button for a takeoff or a go-around.
    GoAround,
}

impl Button {
    /// All of them.
    pub const ALL: [Self; 4] = [
        Self::Disconnect,
        Self::NoseUp,
        Self::NoseDown,
        Self::GoAround,
    ];

    /// Its part of the number in [`BUTTONS`].
    #[must_use]
    pub const fn number(self) -> u8 {
        match self {
            Self::Disconnect => 1,
            Self::NoseUp => 2,
            Self::NoseDown => 4,
            Self::GoAround => 8,
        }
    }
}

/// X-Plane's commands for them. Whatever takes its own autopilot's servos off is the
/// disconnect here. The trim wheel is no switch, and its commands, which end in `_mech`, are
/// not here.
pub const COMMANDS: [(&str, Button); 12] = [
    ("sim/autopilot/servos_off_any", Button::Disconnect),
    ("sim/autopilot/servos_yawd_off_any", Button::Disconnect),
    ("sim/autopilot/servos_yawd_trim_off_any", Button::Disconnect),
    ("sim/autopilot/servos_fdir_off", Button::Disconnect),
    ("sim/autopilot/servos_fdir_yawd_off", Button::Disconnect),
    (
        "sim/autopilot/servos_fdir_yawd_trim_off",
        Button::Disconnect,
    ),
    ("sim/autopilot/ap_disc_trim_interrupt", Button::Disconnect),
    ("sim/flight_controls/pitch_trim_up", Button::NoseUp),
    ("sim/flight_controls/pitch_trim_up_elec", Button::NoseUp),
    ("sim/flight_controls/pitch_trim_down", Button::NoseDown),
    ("sim/flight_controls/pitch_trim_down_elec", Button::NoseDown),
    ("sim/autopilot/take_off_go_around", Button::GoAround),
];

/// Which of [`COMMANDS`] go on, and when each began last.
#[derive(Debug, Clone, Copy, Default)]
pub struct Buttons([Pressed; COMMANDS.len()]);

#[derive(Debug, Clone, Copy, Default)]
struct Pressed {
    held: bool,
    began: Option<Instant>,
}

impl Buttons {
    /// The command at `index` of [`COMMANDS`] begins at `now`.
    pub fn begin(&mut self, index: usize, now: Instant) {
        if let Some(pressed) = self.0.get_mut(index) {
            *pressed = Pressed {
                held: true,
                began: Some(now),
            };
        }
    }

    /// Something else than its commands presses `button` at `now`, and lets go of it.
    pub fn tap(&mut self, button: Button, now: Instant) {
        let mut all = self.0.iter_mut().zip(COMMANDS);
        if let Some((pressed, _)) = all.find(|(_, (_, of))| *of == button) {
            pressed.began = Some(now);
        }
    }

    /// The command at `index` ends.
    pub fn end(&mut self, index: usize) {
        if let Some(pressed) = self.0.get_mut(index) {
            pressed.held = false;
        }
    }

    /// What [`BUTTONS`] is at `now`.
    #[must_use]
    pub fn number(&self, now: Instant) -> u8 {
        let is_told = |pressed: &Pressed| {
            let since = pressed.began.map(|at| now.saturating_duration_since(at));
            pressed.held || since.is_some_and(|since| since < TOLD)
        };
        let told = self.0.iter().zip(COMMANDS);
        let told = told.filter(|(pressed, _)| is_told(pressed));
        told.fold(0, |sum, (_, (_, button))| sum | button.number())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(name: &str) -> usize {
        let named = |(known, _): &(&str, Button)| *known == name;
        COMMANDS.iter().position(named).unwrap()
    }

    #[test]
    fn a_button_is_told_for_as_long_as_any_command_for_it_goes_on() {
        let [one, other] = [
            "sim/autopilot/servos_off_any",
            "sim/autopilot/servos_fdir_off",
        ];
        let start = Instant::now();
        let later = start + TOLD * 10;
        let mut buttons = Buttons::default();
        assert_eq!(buttons.number(start), 0);
        buttons.begin(index(one), start);
        buttons.begin(index(other), start);
        buttons.end(index(one));
        assert_eq!(buttons.number(later), 1);
        buttons.end(index(other));
        assert_eq!(buttons.number(later), 0);
    }

    #[test]
    fn a_press_within_a_frame_is_told_nevertheless() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        let up = index("sim/flight_controls/pitch_trim_up");
        buttons.begin(up, start);
        buttons.end(up);
        assert_eq!(buttons.number(start + TOLD / 2), 2);
        assert_eq!(buttons.number(start + TOLD), 0);
    }

    #[test]
    fn a_tap_is_told_as_long_as_a_short_press() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        buttons.tap(Button::Disconnect, start);
        assert_eq!(buttons.number(start + TOLD / 2), 1);
        assert_eq!(buttons.number(start + TOLD), 0);
    }

    #[test]
    fn the_buttons_are_told_apart_and_no_command_is_named_twice() {
        let sum = Button::ALL.iter().fold(0, |sum, button| {
            assert_eq!(sum & button.number(), 0);
            sum | button.number()
        });
        assert_eq!(sum, 15);
        for (place, (name, _)) in COMMANDS.iter().enumerate() {
            assert_eq!(index(name), place);
        }
        Buttons::default().begin(usize::MAX, Instant::now());
    }
}

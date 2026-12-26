//! The knobs and keys of X-Plane's own glass cockpit that the panel has too.
//!
//! X-Plane has a command for each. The plugin takes those named here while the panel is on the
//! screen, and leaves all others to X-Plane.

pub mod screen;
pub mod servos;
pub mod yoke;

use crate::{Control, Said, Worked};

/// What a command of X-Plane is on the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// The name X-Plane knows it by.
    pub name: &'static str,
    /// The control it works.
    pub control: Control,
    /// How far each command turns the control; 0 where it presses it for as long as it is held.
    pub detents: i8,
}

impl Command {
    /// What is done with the control when the command begins, or when it ends.
    #[must_use]
    pub const fn worked(&self, begins: bool) -> Option<Worked> {
        match (self.detents, begins) {
            (0, true) => Some(Worked::Pressed),
            (0, false) => Some(Worked::Released),
            (by, true) => Some(Worked::Turned(by)),
            (_, false) => None,
        }
    }
}

const fn turn(name: &'static str, control: Control, detents: i8) -> Command {
    Command {
        name,
        control,
        detents,
    }
}

const fn press(name: &'static str, control: Control) -> Command {
    turn(name, control, 0)
}

/// The commands the panel takes. Knobs and keys are those around the pilot's own screen; the
/// keys of the autopilot are around the screen beside it.
pub const COMMANDS: [Command; 34] = [
    turn("sim/GPS/g1000n1_com_outer_up", Control::LeftOuter, 1),
    turn("sim/GPS/g1000n1_com_outer_down", Control::LeftOuter, -1),
    turn("sim/GPS/g1000n1_com_inner_up", Control::LeftInner, 1),
    turn("sim/GPS/g1000n1_com_inner_down", Control::LeftInner, -1),
    press("sim/GPS/g1000n1_com12", Control::LeftInner),
    turn("sim/GPS/g1000n1_fms_outer_up", Control::RightOuter, 1),
    turn("sim/GPS/g1000n1_fms_outer_down", Control::RightOuter, -1),
    turn("sim/GPS/g1000n1_fms_inner_up", Control::RightInner, 1),
    turn("sim/GPS/g1000n1_fms_inner_down", Control::RightInner, -1),
    press("sim/GPS/g1000n1_cursor", Control::RightInner),
    press("sim/GPS/g1000n1_ent", Control::RightInner),
    press("sim/GPS/g1000n1_direct", Control::DirectTo),
    press("sim/GPS/g1000n1_menu", Control::Menu),
    press("sim/GPS/g1000n1_clr", Control::Back),
    turn("sim/GPS/g1000n1_hdg_up", Control::Heading, 1),
    turn("sim/GPS/g1000n1_hdg_down", Control::Heading, -1),
    press("sim/GPS/g1000n1_hdg_sync", Control::Heading),
    turn("sim/GPS/g1000n1_alt_inner_up", Control::Altitude, 1),
    turn("sim/GPS/g1000n1_alt_inner_down", Control::Altitude, -1),
    turn("sim/GPS/g1000n1_alt_outer_up", Control::Altitude, 10),
    turn("sim/GPS/g1000n1_alt_outer_down", Control::Altitude, -10),
    press("sim/GPS/g1000n3_ap", Control::Autopilot),
    press("sim/GPS/g1000n3_fd", Control::Director),
    press("sim/GPS/g1000n3_hdg", Control::HeadingMode),
    press("sim/GPS/g1000n3_nav", Control::NavMode),
    press("sim/GPS/g1000n3_apr", Control::ApproachMode),
    press("sim/GPS/g1000n3_alt", Control::AltitudeMode),
    press("sim/GPS/g1000n3_vs", Control::VerticalSpeedMode),
    press("sim/GPS/g1000n3_vnv", Control::VerticalNavMode),
    press("sim/GPS/g1000n3_flc", Control::AirspeedMode),
    turn("sim/GPS/g1000n3_nose_up", Control::Wheel, -1),
    turn("sim/GPS/g1000n3_nose_down", Control::Wheel, 1),
    turn("sim/GPS/g1000n3_hdg_up", Control::Heading, 1),
    turn("sim/GPS/g1000n3_hdg_down", Control::Heading, -1),
];

/// The commands the panel has taken and not yet seen the end of.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Keys {
    held: Vec<usize>,
    /// The key of the autopilot that was taken as a disconnect.
    disconnects: Option<usize>,
}

impl Keys {
    /// The command at `index` of [`COMMANDS`] begins. While the panel is `shown` it takes it;
    /// `None` leaves it to X-Plane.
    pub fn begin(&mut self, index: usize, shown: bool) -> Option<Said> {
        let command = COMMANDS.get(index).filter(|_| shown)?;
        if !self.held.contains(&index) {
            self.held.push(index);
        }
        command
            .worked(true)
            .map(|worked| Said::Control(command.control, worked))
    }

    /// The command at `index` begins, and the panel is not shown. If ours `flies`, the key of the
    /// autopilot is its disconnect, and this says so. X-Plane's own autopilot would else come on
    /// beside it, and only the yoke could disconnect ours.
    pub fn disconnects(&mut self, index: usize, flies: bool) -> bool {
        let is_key = |command: &Command| command.control == Control::Autopilot;
        let disconnects = flies && COMMANDS.get(index).is_some_and(is_key);
        if disconnects {
            self.disconnects = Some(index);
        }
        disconnects
    }

    /// Whether the command at `index` was taken, by the panel or as a disconnect.
    #[must_use]
    pub fn holds(&self, index: usize) -> bool {
        self.held.contains(&index) || self.disconnects == Some(index)
    }

    /// The command at `index`, which the panel took, ends. A key it pressed is let go of,
    /// even if the panel is no longer shown.
    pub fn end(&mut self, index: usize) -> Option<Said> {
        self.disconnects.take_if(|taken| *taken == index);
        let command = COMMANDS.get(index).filter(|_| self.holds(index))?;
        self.held.retain(|held| *held != index);
        command
            .worked(false)
            .map(|worked| Said::Control(command.control, worked))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_command_is_named_twice_and_every_control_has_one() {
        for (place, command) in COMMANDS.iter().enumerate() {
            let twice = COMMANDS.iter().skip(place + 1);
            assert!(twice.clone().all(|other| other.name != command.name));
        }
        for control in Control::ALL {
            assert!(COMMANDS.iter().any(|command| command.control == control));
        }
    }

    #[test]
    fn a_key_is_held_and_a_knob_turned_once() {
        let named = |name| COMMANDS.iter().find(|command| command.name == name);
        let menu = named("sim/GPS/g1000n1_menu").unwrap();
        assert_eq!(menu.worked(true), Some(Worked::Pressed));
        assert_eq!(menu.worked(false), Some(Worked::Released));
        let knob = named("sim/GPS/g1000n1_fms_inner_down").unwrap();
        assert_eq!(knob.worked(true), Some(Worked::Turned(-1)));
        assert_eq!(knob.worked(false), None);
    }

    #[test]
    fn a_key_the_panel_took_is_let_go_of_whatever_happens() {
        let menu = COMMANDS
            .iter()
            .position(|command| command.control == Control::Menu)
            .unwrap();
        let mut keys = Keys::default();
        assert_eq!(keys.begin(menu, false), None);
        assert_eq!((keys.holds(menu), keys.end(menu)), (false, None));
        let said = |worked| Some(Said::Control(Control::Menu, worked));
        assert_eq!(keys.begin(menu, true), said(Worked::Pressed));
        assert!(keys.holds(menu));
        assert_eq!(keys.end(menu), said(Worked::Released));
        assert!(!keys.holds(menu));
        assert_eq!(keys.begin(usize::MAX, true), None);
    }

    #[test]
    fn the_key_of_the_autopilot_is_a_disconnect_while_ours_flies() {
        let of = |control| {
            COMMANDS
                .iter()
                .position(|command| command.control == control)
        };
        let [key, other] =
            [Control::Autopilot, Control::Director].map(|control| of(control).unwrap());
        let mut keys = Keys::default();
        assert!(!keys.disconnects(key, false) && !keys.holds(key));
        assert!(!keys.disconnects(other, true) && !keys.holds(other));
        assert!(keys.disconnects(key, true) && keys.holds(key));
        assert_eq!(keys.end(key), None, "the panel has no part in it");
        assert!(!keys.holds(key));
    }
}

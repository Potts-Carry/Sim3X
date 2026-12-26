//! The buttons on the yoke, which the avionics hear of through X-Plane.
//!
//! They have nothing to do with the panel's program or the screen, and work whatever becomes
//! of either.

use std::cell::RefCell;
use std::ffi::c_int;
use std::time::Instant;

use sim3x_cockpit::xplane::yoke::{BUTTONS, Button, Buttons, COMMANDS};

use crate::entry;
use crate::raw::{COMMAND_BEGIN, COMMAND_END};
use crate::sim::{Published, Sim, TakenCommands};

thread_local! {
    /// What is held while the plugin is enabled.
    static HELD: RefCell<Buttons> = RefCell::new(Buttons::default());
}

/// The commands of the buttons and the dataref that tells of them, until it is dropped.
#[derive(Debug)]
pub(crate) struct Yoke {
    _commands: TakenCommands,
    _published: Published,
}

impl Yoke {
    /// Listens to the commands, and offers the dataref.
    pub(crate) fn enable(sim: Sim) -> Option<Self> {
        HELD.with_borrow_mut(|held| *held = Buttons::default());
        let Some(published) = sim.publish(BUTTONS, entry::yoke_number, entry::yoke_real) else {
            sim.log("X-Plane does not take the dataref of the yoke's buttons");
            return None;
        };
        let commands = sim.take_commands(COMMANDS.map(|(name, _)| name), entry::yoke_command);
        let known = commands.count();
        sim.log(&format!(
            "tells of the yoke's buttons in {BUTTONS}, by {known} commands"
        ));
        Some(Self {
            _commands: commands,
            _published: published,
        })
    }
}

/// Takes a phase of the command at `index`.
pub(crate) fn command(index: usize, phase: c_int) {
    HELD.with_borrow_mut(|held| match phase {
        COMMAND_BEGIN => held.begin(index, Instant::now()),
        COMMAND_END => held.end(index),
        _ => {}
    });
}

/// The key of the autopilot was pressed for a disconnect.
pub(crate) fn disconnect() {
    HELD.with_borrow_mut(|held| held.tap(Button::Disconnect, Instant::now()));
}

/// What the dataref is now.
pub(crate) fn number() -> u8 {
    HELD.with_borrow(|held| held.number(Instant::now()))
}

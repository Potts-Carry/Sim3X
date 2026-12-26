//! The hands on the yoke, at the panels and in the simulator's aircraft.

use sim3x_avionics::sensed::Yoke;

/// The buttons that are held, and those that were pressed.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Hands {
    /// Those held at the devices that show the panel.
    panels: Yoke,
    /// Those pressed there since the last record, though they may have been let go again.
    tapped: Yoke,
    /// A press of the aircraft's disconnect went on in the last record.
    disconnects: bool,
}

/// What the hands do in one record.
#[derive(Debug, Clone, Copy)]
pub(super) struct Grip {
    /// The buttons held now.
    pub(super) held: Yoke,
    /// Those, and the ones pressed since the last record.
    pub(super) pressed: Yoke,
    /// A press of the aircraft's disconnect begins. The panels send a press of theirs as a key.
    pub(super) disconnects: bool,
}

impl Hands {
    /// The panels tell which buttons are held there from now on.
    pub(super) fn hold(&mut self, yoke: Yoke) {
        self.panels = yoke;
        self.tapped = both(yoke, self.tapped);
    }

    /// Forgets what was pressed and let go again.
    pub(super) fn forget(&mut self) {
        self.tapped = Yoke::default();
    }

    /// Takes what is done in a record that has the `aircraft`'s own buttons, and tells whether
    /// a press of its disconnect goes on.
    pub(super) fn take(&mut self, aircraft: Yoke, disconnects: bool) -> Grip {
        let held = both(self.panels, aircraft);
        let went_on = std::mem::replace(&mut self.disconnects, disconnects);
        Grip {
            held,
            pressed: both(held, std::mem::take(&mut self.tapped)),
            disconnects: disconnects && !went_on,
        }
    }
}

/// The yoke with the hands of two on it. The `first` has the trim switch if both hold it.
fn both(first: Yoke, second: Yoke) -> Yoke {
    Yoke {
        disconnect: first.disconnect || second.disconnect,
        trim: if first.trim == 0 {
            second.trim
        } else {
            first.trim
        },
    }
}

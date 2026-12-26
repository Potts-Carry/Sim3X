//! The avionics beside the simulator.

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use sim3x_avionics::Suite;
use sim3x_beside::{Setup, Stepped};
use sim3x_panel::unit_folder;

use crate::simulator::Msfs;
use crate::{Arguments, HostError};

/// The flight deck beside Microsoft Flight Simulator.
#[derive(Debug)]
pub struct Host(sim3x_beside::Host<Msfs>);

impl Host {
    /// Loads the navigation data and the unit's memory, and begins to listen for the devices
    /// that show the panel. The simulator is called as soon as the host runs, and need not be
    /// there yet.
    ///
    /// # Errors
    ///
    /// When the address for the devices cannot be listened on, or the unit's folder cannot be
    /// used.
    pub fn open_blocking(arguments: &Arguments) -> Result<Self, HostError> {
        let folder = arguments
            .folder
            .clone()
            .or_else(|| unit_folder("msfs-panel"))
            .ok_or(HostError::NoFolder)?;
        let setup = Setup {
            panel: arguments.panel,
            folder,
            navdata: arguments.navdata.clone(),
            terrain: arguments.terrain.clone(),
            failures: arguments.failures.clone(),
        };
        sim3x_beside::Host::open_blocking(Msfs::at(arguments.simconnect), setup).map(Self)
    }

    /// Where the devices that show the panel connect.
    #[must_use]
    pub const fn panel_address(&self) -> SocketAddr {
        self.0.panel_address()
    }

    /// The avionics.
    #[must_use]
    pub const fn suite(&self) -> &Suite {
        self.0.suite()
    }

    /// Runs until `stop` is set, gives the pilot the controls, and then keeps the unit's
    /// memory.
    ///
    /// # Errors
    ///
    /// None that is of the simulator: one that is closed is waited for.
    pub fn run_blocking(self, stop: &AtomicBool) -> Result<(), HostError> {
        self.0.run_blocking(stop)
    }

    /// Waits a little for the next frame and has the avionics go on with it, or without it.
    /// Does what the crews at the panels ask, and shows them the outcome. It is `now` as this
    /// begins.
    ///
    /// # Errors
    ///
    /// None that is of the simulator: one that is closed is waited for.
    pub fn step_blocking(&mut self, now: Instant) -> Result<Stepped, HostError> {
        self.0.step_blocking(now)
    }
}

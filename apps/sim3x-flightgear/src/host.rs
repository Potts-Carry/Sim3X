//! The avionics beside FlightGear.

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use sim3x_avionics::Suite;
use sim3x_beside::{Setup, Stepped};
use sim3x_panel::unit_folder;
use tracing::info;

use crate::lines::Lines;
use crate::{Arguments, HostError};

/// The flight deck beside FlightGear.
#[derive(Debug)]
pub struct Host(sim3x_beside::Host<Lines>);

impl Host {
    /// Loads the navigation data and the unit's memory, and begins to listen for FlightGear
    /// and for the devices that show the panel.
    ///
    /// # Errors
    ///
    /// When an address cannot be listened on, or the unit's folder cannot be used.
    pub fn open_blocking(arguments: &Arguments) -> Result<Self, HostError> {
        let folder = arguments
            .folder
            .clone()
            .or_else(|| unit_folder("flightgear-panel"))
            .ok_or(HostError::NoFolder)?;
        let lines = Lines::bind(arguments)?;
        info!(address = %lines.address(), "waiting for FlightGear's records");
        let setup = Setup {
            panel: arguments.panel,
            folder,
            navdata: arguments.navdata.clone(),
            terrain: arguments.terrain.clone(),
            failures: arguments.failures.clone(),
        };
        sim3x_beside::Host::open_blocking(lines, setup).map(Self)
    }

    /// Where FlightGear's records come in.
    #[must_use]
    pub const fn records_address(&self) -> SocketAddr {
        self.0.simulator().address()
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

    /// Runs until `stop` is set, and then keeps the unit's memory.
    ///
    /// # Errors
    ///
    /// When FlightGear's records can no longer be received.
    pub fn run_blocking(self, stop: &AtomicBool) -> Result<(), HostError> {
        self.0.run_blocking(stop)
    }

    /// Waits a little for the next record and has the avionics go on with it, or without it.
    /// Does what the crews at the panels ask, and shows them the outcome. It is `now` as this
    /// begins.
    ///
    /// # Errors
    ///
    /// When FlightGear's records can no longer be received.
    pub fn step_blocking(&mut self, now: Instant) -> Result<Stepped, HostError> {
        self.0.step_blocking(now)
    }
}

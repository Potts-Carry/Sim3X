//! The avionics beside X-Plane.

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use sim3x_avionics::Suite;
use sim3x_beside::{Setup, Stepped};
use sim3x_panel::unit_folder;

use crate::link::Link;
use crate::{Arguments, HostError};

/// The flight deck beside X-Plane.
#[derive(Debug)]
pub struct Host(sim3x_beside::Host<Link>);

impl Host {
    /// Loads the navigation data and the unit's memory, and begins to listen for X-Plane and
    /// for the devices that show the panel. X-Plane may be started later.
    ///
    /// # Errors
    ///
    /// When an address cannot be used, or the unit's folder cannot.
    pub fn open_blocking(arguments: &Arguments) -> Result<Self, HostError> {
        let folder = arguments
            .folder
            .clone()
            .or_else(|| unit_folder("xplane-panel"))
            .ok_or(HostError::NoFolder)?;
        let link = Link::open(arguments.xplane, arguments.air)?;
        let setup = Setup {
            panel: arguments.panel,
            folder,
            navdata: arguments.navdata.clone(),
            terrain: arguments.terrain.clone(),
            failures: arguments.failures.clone(),
        };
        sim3x_beside::Host::open_blocking(link, setup).map(Self)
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

    /// Runs until `stop` is set, then gives the controls back and keeps the unit's memory.
    ///
    /// # Errors
    ///
    /// When X-Plane's datarefs can no longer be received.
    pub fn run_blocking(self, stop: &AtomicBool) -> Result<(), HostError> {
        self.0.run_blocking(stop)
    }

    /// Waits a little for the next record and has the avionics go on with it, or without it.
    /// Does what the crews at the panels ask, and shows them the outcome. It is `now` as this
    /// begins.
    ///
    /// # Errors
    ///
    /// When X-Plane's datarefs can no longer be received.
    pub fn step_blocking(&mut self, now: Instant) -> Result<Stepped, HostError> {
        self.0.step_blocking(now)
    }
}

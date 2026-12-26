//! The package that shows the Sim3X panel inside the cockpits of Microsoft Flight Simulator 2024.
//!
//! The simulator's displays with the avionics `AS1000v2` load plugins: scripts that a package
//! names for them. Ours shows the pictures of `sim3x-display --cockpit` on the primary one. No
//! file of the simulator is changed, and none is in the package.

mod neighbours;
mod package;

pub use package::{NAME, PackageError, naming, write_into};

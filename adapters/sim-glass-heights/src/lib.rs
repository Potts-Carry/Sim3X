//! Terrain heights around an aircraft, for avionics beside a simulator that does not tell its own.
// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//!
//! [`Heights`] has them from the public elevation tiles in the Terrarium form, the same that the
//! maps of a panel are drawn from. A thread of its own [fetches](Fetch) the tiles around the
//! aircraft, one at a time, and keeps them on disk; whoever asks for a height reads memory
//! and never waits. Heights are above mean sea level, as the tiles have them.
//!
//! A height that is not known is `None`, never sea level: a terrain alert would go quiet over it.
//! Near the aircraft only fine tiles answer, since a coarse one flattens a peak.

mod fetch;
mod heights;
mod layers;
mod lowland;
mod shelf;
mod store;
#[cfg(test)]
mod tests;
mod tile;
mod worker;

pub use fetch::{Fetch, FetchError, Https};
pub use heights::Heights;

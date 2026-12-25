//! What the needle and the pointers follow.

use serde::{Deserialize, Serialize};

use crate::suite::nav::{BearingSource, NavSource};

/// Changes the navigation source or a pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NavCommand {
    /// The next source.
    NextSource,
    /// A source.
    Source(NavSource),
    /// What a bearing pointer points at.
    Bearing(u8, BearingSource),
}

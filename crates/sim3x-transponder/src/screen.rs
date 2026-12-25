//! What the unit's own screen shows, as values.

use sim3x_lines::{Code, TransponderMode};

/// What the screen shows. A dark one shows nothing at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// The mode.
    pub mode: TransponderMode,
    /// The figures in the place of the code.
    pub figures: Figures,
}

/// The large figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Figures {
    /// The code in use.
    InUse(Code),
    /// A code that is being entered. A place that is not filled yet is an underscored blank
    /// (XCD-004).
    Entry([Option<u8>; 4]),
}

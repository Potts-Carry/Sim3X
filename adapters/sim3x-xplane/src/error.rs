//! Why a datagram is no record.

/// Why a datagram from X-Plane is no record.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RecordError {
    /// It is something else that X-Plane sends, or not from X-Plane.
    #[error("the datagram of {length} bytes has no datarefs")]
    Foreign {
        /// Its length.
        length: usize,
    },
    /// Not everything that was asked for is in it: X-Plane has not taken every request yet, or
    /// one was lost.
    #[error("{} of the datarefs asked for are missing", missing.len())]
    Incomplete {
        /// The numbers of those that are missing, by which [`requests`](crate::requests) asks.
        missing: Vec<usize>,
    },
}

//! Hands a socket no more at once than it carries quickly.

#[cfg(test)]
mod tests;

use std::io::Write;

/// The most that is written at once. Windows takes more than twice as long to carry a picture
/// of three megabytes to another program of the computer when it is given all of it.
const PIECE: usize = 65_536;

/// Writes to the socket in it a piece at a time.
#[derive(Debug)]
pub(super) struct Pieces<W>(pub(super) W);

impl<W: Write> Write for Pieces<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.write(bytes.get(..PIECE).unwrap_or(bytes))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

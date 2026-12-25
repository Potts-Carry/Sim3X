use super::*;
use crate::Picture;
use crate::wire::{Shown, read_shown, write_picture};

/// A socket that takes all it is given, and keeps how much came at once.
#[derive(Default)]
struct Socket {
    taken: Vec<u8>,
    most: usize,
}

impl Write for Socket {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.taken.extend(bytes);
        self.most = self.most.max(bytes.len());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_picture_goes_in_pieces_and_arrives_whole() {
    // Its last piece is not a full one.
    let size = [317, 241];
    let rgba: Vec<u8> = (0..317 * 241 * 4).map(|at| (at % 251) as u8).collect();
    let mut socket = Socket::default();
    write_picture(&mut Pieces(&mut socket), size, &rgba).unwrap();
    assert_eq!(socket.most, PIECE);
    let mut picture = Picture::default();
    let shown = read_shown(&mut socket.taken.as_slice(), &mut picture).unwrap();
    assert_eq!(shown, Shown::Picture);
    assert_eq!(picture.size(), size);
    assert_eq!(picture.rgba(), rgba);
}

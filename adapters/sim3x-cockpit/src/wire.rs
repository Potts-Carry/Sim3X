//! What goes over the socket: a kind, a length and a body, numbers with the low byte first.

use std::io::{Read, Write};

use crate::{CockpitError, Control, Phase, Picture, Said, Worked};

/// The first bytes of either end.
const MAGIC: [u8; 8] = *b"SIM3XCPT";
/// The version of everything below; it goes up with any change.
const VERSION: u16 = 1;
/// The widest and the tallest picture.
const LARGEST: u32 = 4_096;
/// The longest thing said, bytes.
const LONGEST_SAID: usize = 16;

const PICTURE: u8 = 1;
const SAME: u8 = 2;
const DARK: u8 = 3;
const TOUCH: u8 = 4;
const WHEEL: u8 = 5;
const CONTROL: u8 = 6;
const HERE: u8 = 7;

/// What came from the panel's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shown {
    /// A new picture, which is now in the buffer that was given.
    Picture,
    /// The picture sent last is still the present one.
    Same,
    /// There is nothing to show.
    Dark,
}

/// Greets the other end. The cockpit says the `size` of the picture it wants.
pub(crate) fn greet(to: &mut impl Write, size: [u32; 2]) -> std::io::Result<()> {
    let mut hello = Vec::with_capacity(14);
    hello.extend_from_slice(&MAGIC);
    hello.extend_from_slice(&VERSION.to_le_bytes());
    hello.extend_from_slice(&side_bytes(size));
    to.write_all(&hello)
}

/// Takes the other end's greeting, and the size in it.
pub(crate) fn greeted(from: &mut impl Read) -> Result<[u32; 2], CockpitError> {
    let mut magic = [0_u8; 8];
    from.read_exact(&mut magic)?;
    if magic != MAGIC {
        return Err(CockpitError::Foreign("it does not greet as one of us"));
    }
    let mut version = [0_u8; 2];
    from.read_exact(&mut version)?;
    let other = u16::from_le_bytes(version);
    if other != VERSION {
        return Err(CockpitError::OtherVersion {
            own: VERSION,
            other,
        });
    }
    read_size(from)
}

/// Whether a picture can be of this size.
pub(crate) fn is_size([width, height]: [u32; 2]) -> bool {
    (1..=LARGEST).contains(&width) && (1..=LARGEST).contains(&height)
}

fn side_bytes(size: [u32; 2]) -> [u8; 4] {
    let [[a, b], [c, d]] = size.map(|side| (side.min(LARGEST) as u16).to_le_bytes());
    [a, b, c, d]
}

fn read_size(from: &mut impl Read) -> Result<[u32; 2], CockpitError> {
    let mut bytes = [0_u8; 4];
    from.read_exact(&mut bytes)?;
    let [a, b, c, d] = bytes;
    Ok([[a, b], [c, d]].map(|side| u32::from(u16::from_le_bytes(side))))
}

pub(crate) fn write_picture(
    to: &mut impl Write,
    size: [u32; 2],
    rgba: &[u8],
) -> std::io::Result<()> {
    let mut head = [PICTURE, 0, 0, 0, 0];
    if let Some(place) = head.get_mut(1..) {
        place.copy_from_slice(&side_bytes(size));
    }
    to.write_all(&head)?;
    to.write_all(rgba)
}

pub(crate) fn write_same(to: &mut impl Write) -> std::io::Result<()> {
    to.write_all(&[SAME])
}

pub(crate) fn write_dark(to: &mut impl Write) -> std::io::Result<()> {
    to.write_all(&[DARK])
}

/// Waits for what is shown next, and reads a new picture into `into`.
pub(crate) fn read_shown(from: &mut impl Read, into: &mut Picture) -> Result<Shown, CockpitError> {
    let mut kind = [0_u8; 1];
    from.read_exact(&mut kind)?;
    match kind {
        [PICTURE] => {}
        [SAME] => return Ok(Shown::Same),
        [DARK] => return Ok(Shown::Dark),
        _ => return Err(CockpitError::Foreign("it shows no known kind of thing")),
    }
    let size = read_size(from)?;
    if !is_size(size) {
        return Err(CockpitError::Foreign("a picture has an impossible size"));
    }
    from.read_exact(into.make_room(size))?;
    Ok(Shown::Picture)
}

/// Writes what was `said`, or with `None` that the cockpit is still there.
pub(crate) fn write_said(to: &mut impl Write, said: Option<Said>) -> std::io::Result<()> {
    let mut body = Vec::with_capacity(LONGEST_SAID);
    let kind = match said {
        None => HERE,
        Some(Said::Touch { phase, at }) => {
            body.push(phase as u8);
            at.iter().for_each(|side| body.extend(side.to_le_bytes()));
            TOUCH
        }
        Some(Said::Wheel { at: [x, y], rows }) => {
            [x, y, rows]
                .iter()
                .for_each(|number| body.extend(number.to_le_bytes()));
            WHEEL
        }
        Some(Said::Control(control, worked)) => {
            let (what, by) = match worked {
                Worked::Pressed => (0, 0),
                Worked::Released => (1, 0),
                Worked::Turned(by) => (2, by),
            };
            body.extend([control as u8, what, by.to_le_bytes()[0]]);
            CONTROL
        }
    };
    let mut message = vec![kind, body.len() as u8];
    message.append(&mut body);
    to.write_all(&message)
}

/// Waits for what is said next; `None` when the cockpit is only still there.
pub(crate) fn read_said(from: &mut impl Read) -> Result<Option<Said>, CockpitError> {
    let mut head = [0_u8; 2];
    from.read_exact(&mut head)?;
    let [kind, length] = head;
    let mut room = [0_u8; LONGEST_SAID];
    let body = room
        .get_mut(..usize::from(length))
        .ok_or(CockpitError::Foreign("it says too much"))?;
    from.read_exact(body)?;
    if kind == HERE {
        return Ok(None);
    }
    said(kind, body)
        .map(Some)
        .ok_or(CockpitError::Foreign("it says what means nothing"))
}

fn said(kind: u8, body: &[u8]) -> Option<Said> {
    match (kind, body) {
        (TOUCH, [phase, at @ ..]) => {
            let ([x, y], []) = numbers(at)? else {
                return None;
            };
            let phase = Phase::of(*phase)?;
            Some(Said::Touch { phase, at: [x, y] })
        }
        (WHEEL, body) => {
            let ([x, y, rows], []) = numbers(body)? else {
                return None;
            };
            Some(Said::Wheel { at: [x, y], rows })
        }
        (CONTROL, [control, what, by]) => {
            let worked = match what {
                0 => Worked::Pressed,
                1 => Worked::Released,
                2 => Worked::Turned(i8::from_le_bytes([*by])),
                _ => return None,
            };
            Some(Said::Control(Control::of(*control)?, worked))
        }
        _ => None,
    }
}

/// The first `N` numbers in `bytes`, all finite, and the bytes after them.
fn numbers<const N: usize>(bytes: &[u8]) -> Option<([f32; N], &[u8])> {
    let mut rest = bytes;
    let mut found = [0.0_f32; N];
    for number in &mut found {
        let (four, after) = rest.split_first_chunk::<4>()?;
        *number = Some(f32::from_le_bytes(*four)).filter(|number| number.is_finite())?;
        rest = after;
    }
    Some((found, rest))
}

#[cfg(test)]
mod tests;

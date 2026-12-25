//! What goes over the socket: a kind, a length and a body, numbers with the low byte first.

use std::io::{Read, Write};

use crate::{
    CockpitError, Control, Device, MOST_TEXTURES, Offer, Phase, Picture, Ready, Said, Texture,
    Worked,
};

/// The first bytes of either end.
const MAGIC: [u8; 8] = *b"SIM3XCPT";
/// The version of everything below; it goes up with any change.
const VERSION: u16 = 2;
/// The pilot's own screen, the only one there is so far.
const PILOT: u8 = 0;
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
const DEVICE: u8 = 8;
const ANSWER: u8 = 9;
const FREE: u8 = 10;
const OFFER: u8 = 11;
const READY: u8 = 12;

/// What came from the panel's program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Shown {
    /// A new picture, which is now in the buffer that was given.
    Picture,
    /// The picture sent last is still the present one.
    Same,
    /// There is nothing to show.
    Dark,
    /// Textures for the pictures to come.
    Offer(Offer),
    /// A picture is finished in one of them.
    Ready(Ready),
}

/// What came from the cockpit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Told {
    /// It is still there.
    Here,
    /// The crew did this.
    Said(Said),
    /// It can open textures of this graphics processor.
    Device(Device),
    /// Whether it has opened those offered.
    Answer(bool),
    /// It has done with this texture.
    Free(u8),
}

/// Greets the other end. The cockpit says which screen it is, and the `size` of the picture it
/// wants.
pub(crate) fn greet(to: &mut impl Write, size: [u32; 2]) -> std::io::Result<()> {
    let mut hello = Vec::with_capacity(15);
    hello.extend_from_slice(&MAGIC);
    hello.extend_from_slice(&VERSION.to_le_bytes());
    hello.push(PILOT);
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
    let mut screen = [0_u8; 1];
    from.read_exact(&mut screen)?;
    if screen != [PILOT] {
        return Err(CockpitError::Foreign(
            "it is a screen the panel does not have",
        ));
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

pub(crate) fn write_offer(to: &mut impl Write, offer: &Offer) -> std::io::Result<()> {
    let mut message = vec![OFFER, offer.textures.len() as u8];
    message.extend(offer.process.to_le_bytes());
    for texture in &offer.textures {
        for number in [texture.bytes, texture.memory, texture.semaphore] {
            message.extend(number.to_le_bytes());
        }
    }
    to.write_all(&message)
}

fn read_offer(from: &mut impl Read) -> Result<Offer, CockpitError> {
    let mut count = [0_u8; 1];
    from.read_exact(&mut count)?;
    let count = usize::from(u8::from_le_bytes(count));
    if !(1..=MOST_TEXTURES).contains(&count) {
        return Err(CockpitError::Foreign(
            "it offers no possible number of textures",
        ));
    }
    let mut process = [0_u8; 4];
    from.read_exact(&mut process)?;
    let mut textures = Vec::with_capacity(count);
    for _ in 0..count {
        textures.push(Texture {
            bytes: read_number(from)?,
            memory: read_number(from)?,
            semaphore: read_number(from)?,
        });
    }
    Ok(Offer {
        process: u32::from_le_bytes(process),
        textures,
    })
}

pub(crate) fn write_ready(to: &mut impl Write, ready: Ready) -> std::io::Result<()> {
    let mut message = vec![READY, ready.texture];
    message.extend(ready.number.to_le_bytes());
    to.write_all(&message)
}

fn read_ready(from: &mut impl Read) -> Result<Ready, CockpitError> {
    let mut texture = [0_u8; 1];
    from.read_exact(&mut texture)?;
    Ok(Ready {
        texture: u8::from_le_bytes(texture),
        number: read_number(from)?,
    })
}

fn read_number(from: &mut impl Read) -> Result<u64, CockpitError> {
    let mut bytes = [0_u8; 8];
    from.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

/// Waits for what is shown next, and reads a new picture into `into`.
pub(crate) fn read_shown(from: &mut impl Read, into: &mut Picture) -> Result<Shown, CockpitError> {
    let mut kind = [0_u8; 1];
    from.read_exact(&mut kind)?;
    match kind {
        [PICTURE] => {}
        [SAME] => return Ok(Shown::Same),
        [DARK] => return Ok(Shown::Dark),
        [OFFER] => return read_offer(from).map(Shown::Offer),
        [READY] => return read_ready(from).map(Shown::Ready),
        _ => return Err(CockpitError::Foreign("it shows no known kind of thing")),
    }
    let size = read_size(from)?;
    if !is_size(size) {
        return Err(CockpitError::Foreign("a picture has an impossible size"));
    }
    from.read_exact(into.make_room(size))?;
    Ok(Shown::Picture)
}

/// Writes what the cockpit has to tell.
pub(crate) fn write_told(to: &mut impl Write, told: Told) -> std::io::Result<()> {
    let mut body = Vec::with_capacity(LONGEST_SAID);
    let kind = match told {
        Told::Here => HERE,
        Told::Device(device) => {
            body.extend(device);
            DEVICE
        }
        Told::Answer(taken) => {
            body.push(u8::from(taken));
            ANSWER
        }
        Told::Free(texture) => {
            body.push(texture);
            FREE
        }
        Told::Said(Said::Touch { phase, at }) => {
            body.push(phase as u8);
            at.iter().for_each(|side| body.extend(side.to_le_bytes()));
            TOUCH
        }
        Told::Said(Said::Wheel { at: [x, y], rows }) => {
            [x, y, rows]
                .iter()
                .for_each(|number| body.extend(number.to_le_bytes()));
            WHEEL
        }
        Told::Said(Said::Control(control, worked)) => {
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

/// Waits for what the cockpit tells next.
pub(crate) fn read_told(from: &mut impl Read) -> Result<Told, CockpitError> {
    let mut head = [0_u8; 2];
    from.read_exact(&mut head)?;
    let [kind, length] = head;
    let mut room = [0_u8; LONGEST_SAID];
    let body = room
        .get_mut(..usize::from(length))
        .ok_or(CockpitError::Foreign("it says too much"))?;
    from.read_exact(body)?;
    let told = match (kind, &*body) {
        (HERE, _) => Some(Told::Here),
        (DEVICE, body) => body.try_into().ok().map(Told::Device),
        (ANSWER, [taken @ (0 | 1)]) => Some(Told::Answer(*taken == 1)),
        (FREE, [texture]) => Some(Told::Free(*texture)),
        (kind, body) => said(kind, body).map(Told::Said),
    };
    told.ok_or(CockpitError::Foreign("it says what means nothing"))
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

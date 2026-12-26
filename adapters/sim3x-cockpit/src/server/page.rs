//! A WebSocket (RFC 6455), for a screen that is a page inside the simulator.
//!
//! Every page a browser has open can call a socket of this computer, and whoever is let in works
//! the autopilot. A browser always tells where its page is from, and no page can change that: so
//! only pages from the simulator's own files are let in.

mod parts;

use std::io::{Error, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::sync::Mutex;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sha1::{Digest as _, Sha1};

use super::locked;
use super::pieces::Pieces;
use crate::CockpitError;

/// Where the simulator's own pages are from.
const SIMULATOR: &str = "coui://";
/// The longest request that is read, bytes.
const LONGEST: usize = 8_192;
/// What RFC 6455 has added to the key of the request.
const ADDED: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/// A picture, of which so many parts follow, each a message of its own. The page draws them
/// together, over the picture before.
const PARTS: u8 = 8;

const FIN: u8 = 0x80;
const MASKED: u8 = 0x80;
const BINARY: u8 = 2;
const CLOSE: u8 = 8;
/// The last word to a page whose place another has: one of the numbers that programs may
/// choose, the higher byte first, and the reason, by which cockpit.js knows it.
const REPLACED: &[u8] = b"\x0F\xA0replaced";
const PING: u8 = 9;
const PONG: u8 = 10;

/// The message that is being read.
#[derive(Debug, Default)]
struct Reading {
    /// Bytes of it that are still to come.
    left: u64,
    mask: [u8; 4],
    /// The place in the mask of the next byte.
    at: usize,
}

/// A page that has been let in. What is written at once is one message; what it says is read as
/// one row of bytes.
#[derive(Debug)]
pub(super) struct Page {
    stream: TcpStream,
    reading: Mutex<Reading>,
    writing: Mutex<()>,
}

impl Page {
    /// Reads the page's request on `stream`, and lets it in.
    pub(super) fn answer(mut stream: TcpStream) -> Result<Self, CockpitError> {
        let request = request(&mut stream)?;
        let Some(accept) = accepted(&request) else {
            stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n")?;
            return Err(CockpitError::Foreign("no page of the simulator"));
        };
        let answer = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\
             Connection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
        );
        stream.write_all(answer.as_bytes())?;
        Ok(Self {
            stream,
            reading: Mutex::default(),
            writing: Mutex::default(),
        })
    }

    pub(super) const fn stream(&self) -> &TcpStream {
        &self.stream
    }

    /// Sends what is different in the picture `rgba` of `size` from `before`, which the page
    /// has or is about to have. See [`parts::changed`] for `opaque`.
    pub(super) fn show(
        &self,
        size: [u32; 2],
        before: &[u8],
        rgba: &[u8],
        opaque: bool,
    ) -> std::io::Result<()> {
        let parts = parts::changed(size, before, rgba, opaque)?;
        let [low, high] = (parts.len() as u16).to_le_bytes();
        self.send(BINARY, &[PARTS, low, high])?;
        parts.iter().try_for_each(|part| self.send(BINARY, part))
    }

    pub(super) fn write(&self, bytes: &[u8]) -> std::io::Result<usize> {
        self.send(BINARY, bytes)?;
        Ok(bytes.len())
    }

    fn send(&self, kind: u8, body: &[u8]) -> std::io::Result<()> {
        let mut head = vec![FIN | kind];
        match body.len() {
            short @ 0..=125 => head.push(short as u8),
            middle @ 126..=0xFFFF => {
                head.push(126);
                head.extend((middle as u16).to_be_bytes());
            }
            long => {
                head.push(127);
                head.extend((long as u64).to_be_bytes());
            }
        }
        let _one_at_a_time = locked(&self.writing);
        (&self.stream).write_all(&head)?;
        // Several writes, but one message: its head has told the length.
        Pieces(&self.stream).write_all(body)
    }

    /// Ends the talk, since another has the page's place.
    pub(super) fn say_replaced(&self) -> std::io::Result<()> {
        self.send(CLOSE, REPLACED)
    }

    pub(super) fn read(&self, into: &mut [u8]) -> std::io::Result<usize> {
        if into.is_empty() {
            return Ok(0);
        }
        let mut reading = locked(&self.reading);
        while reading.left == 0 {
            if !self.begin(&mut reading)? {
                return Ok(0);
            }
        }
        let most = usize::try_from(reading.left).unwrap_or(usize::MAX);
        let room = into.len().min(most);
        let into = into.get_mut(..room).unwrap_or_default();
        let count = (&self.stream).read(into)?;
        for (byte, mask) in into
            .iter_mut()
            .zip(reading.mask.iter().cycle().skip(reading.at))
        {
            *byte ^= mask;
        }
        reading.at = (reading.at + count) % 4;
        reading.left = reading.left.saturating_sub(count as u64);
        Ok(count)
    }

    /// Reads the head of the next message with something said in it. Tells `false` when the page
    /// has ended the talk.
    fn begin(&self, reading: &mut Reading) -> std::io::Result<bool> {
        let mut from = &self.stream;
        let mut head = [0_u8; 2];
        from.read_exact(&mut head)?;
        let [kind, length] = head;
        if length & MASKED == 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "a page masks all it says",
            ));
        }
        let length = match length & !MASKED {
            126 => {
                let mut more = [0_u8; 2];
                from.read_exact(&mut more)?;
                u64::from(u16::from_be_bytes(more))
            }
            127 => {
                let mut more = [0_u8; 8];
                from.read_exact(&mut more)?;
                u64::from_be_bytes(more)
            }
            short => u64::from(short),
        };
        let mut mask = [0_u8; 4];
        from.read_exact(&mut mask)?;
        let kind = kind & 0x0F;
        if kind < CLOSE {
            *reading = Reading {
                left: length,
                mask,
                at: 0,
            };
            return Ok(true);
        }
        let mut room = [0_u8; 125];
        let body = usize::try_from(length)
            .ok()
            .and_then(|length| room.get_mut(..length))
            .ok_or_else(|| Error::new(ErrorKind::InvalidData, "a long word of control"))?;
        from.read_exact(body)?;
        if kind == PING {
            for (byte, mask) in body.iter_mut().zip(mask.iter().cycle()) {
                *byte ^= mask;
            }
            self.send(PONG, body)?;
        }
        Ok(kind != CLOSE)
    }
}

/// Reads a request up to its empty line, and nothing after it.
fn request(from: &mut impl Read) -> Result<String, CockpitError> {
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        if request.len() >= LONGEST {
            return Err(CockpitError::Foreign("its request has no end"));
        }
        let mut byte = [0_u8; 1];
        from.read_exact(&mut byte)?;
        request.extend(byte);
    }
    String::from_utf8(request).map_err(|_| CockpitError::Foreign("its request is no text"))
}

/// The word that lets the page of `request` in, if it asks for a WebSocket and is the
/// simulator's.
fn accepted(request: &str) -> Option<String> {
    let field = |name: &str| {
        let mut found = request.lines().skip(1).filter_map(|line| {
            let (is, value) = line.split_once(':')?;
            is.eq_ignore_ascii_case(name).then(|| value.trim())
        });
        // Two of them are no answer.
        found.next().filter(|_| found.next().is_none())
    };
    let is_simulator = field("Origin")?
        .get(..SIMULATOR.len())
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case(SIMULATOR));
    if !is_simulator || !field("Upgrade")?.eq_ignore_ascii_case("websocket") {
        return None;
    }
    let key = field("Sec-WebSocket-Key")?;
    Some(STANDARD.encode(Sha1::digest(format!("{key}{ADDED}"))))
}

#[cfg(test)]
mod tests;

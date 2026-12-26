//! The line to a screen: the socket itself, or a WebSocket on it for the page of an instrument.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};

#[cfg(feature = "page")]
use super::page::Page;
use super::pieces::Pieces;
use crate::{CockpitError, wire};

/// Carries the same bytes either way.
#[derive(Debug)]
pub(super) enum Line {
    Plain(TcpStream),
    #[cfg(feature = "page")]
    Page(Page),
}

impl Line {
    /// Finds out who calls on `stream`: a page begins with a request of the web.
    pub(super) fn answer(stream: TcpStream) -> Result<Self, CockpitError> {
        #[cfg(feature = "page")]
        {
            let mut first = [0_u8; 1];
            stream.peek(&mut first)?;
            if first == *b"G" {
                return Page::answer(stream).map(Self::Page);
            }
        }
        Ok(Self::Plain(stream))
    }

    /// How many pictures may be on their way that the screen has not drawn. A page keeps all it
    /// is sent, however late it is, so it would show older and older pictures; but it unpacks
    /// several at once.
    pub(super) const fn most_on_the_way(&self) -> Option<u8> {
        match self {
            Self::Plain(_) => None,
            #[cfg(feature = "page")]
            Self::Page(_) => Some(3),
        }
    }

    /// Sends the picture `rgba` of `size` after the one `before`, which is empty if
    /// all of it is to go. A page is told only what has changed, `opaque` or not.
    #[cfg_attr(
        not(feature = "page"),
        expect(unused_variables, reason = "a page needs it")
    )]
    pub(super) fn show(
        &self,
        size: [u32; 2],
        before: &[u8],
        rgba: &[u8],
        opaque: bool,
    ) -> std::io::Result<()> {
        match self {
            Self::Plain(stream) => wire::write_picture(&mut Pieces(stream), size, rgba),
            #[cfg(feature = "page")]
            Self::Page(page) => page.show(size, before, rgba, opaque),
        }
    }

    /// Tells the screen that another has its place. Only a page has a word for that; tells
    /// `false` when it cannot be told.
    pub(super) fn say_replaced(&self) -> bool {
        match self {
            Self::Plain(_) => false,
            #[cfg(feature = "page")]
            Self::Page(page) => page.say_replaced().is_ok(),
        }
    }

    /// Ends it for both ends.
    pub(super) fn shutdown(&self) {
        let stream = match self {
            Self::Plain(stream) => stream,
            #[cfg(feature = "page")]
            Self::Page(page) => page.stream(),
        };
        stream.shutdown(Shutdown::Both).ok();
    }
}

impl Read for &Line {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Line::Plain(stream) => (&mut &*stream).read(into),
            #[cfg(feature = "page")]
            Line::Page(page) => page.read(into),
        }
    }
}

impl Write for &Line {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self {
            Line::Plain(stream) => (&mut &*stream).write(bytes),
            #[cfg(feature = "page")]
            Line::Page(page) => page.write(bytes),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

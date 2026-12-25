//! One screen in a cockpit, as the panel's program has it.

use std::net::TcpStream;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use super::line::Line;
use super::locked;
use crate::wire;
use crate::{CockpitError, Said};

/// A screen says something at least twice a second; one this quiet is gone. So is one that
/// takes nothing for as long.
const QUIET: Duration = Duration::from_secs(5);

/// What to send next.
#[derive(Debug)]
pub(super) enum Next {
    Picture(Arc<Vec<u8>>),
    Same,
    Dark,
}

#[derive(Debug, Default)]
struct Outbox {
    next: Option<Next>,
    closed: bool,
    /// Pictures on their way that the screen has not said it drew.
    on_the_way: u8,
}

/// A screen that has been greeted.
#[derive(Debug)]
pub(super) struct Viewer {
    line: Line,
    wants: [u32; 2],
    outbox: Mutex<Outbox>,
    waiting: Condvar,
}

impl Viewer {
    pub(super) fn greet(stream: TcpStream) -> Result<Self, CockpitError> {
        // On some systems it is as the listener is.
        stream.set_nonblocking(false)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(QUIET))?;
        stream.set_write_timeout(Some(QUIET))?;
        let line = Line::answer(stream)?;
        let wants = wire::greeted(&mut &line)?;
        if !wire::is_size(wants) {
            return Err(CockpitError::Foreign("it wants a picture of no size"));
        }
        wire::greet(&mut &line, wants)?;
        Ok(Self {
            line,
            wants,
            outbox: Mutex::default(),
            waiting: Condvar::new(),
        })
    }

    pub(super) const fn wants(&self) -> [u32; 2] {
        self.wants
    }

    /// Sends `next`, in place of an older picture that still waits. A picture that waits is
    /// not lost to the word that it is still the present one.
    pub(super) fn send(&self, next: Next) {
        let mut outbox = locked(&self.outbox);
        if !(matches!(next, Next::Same) && outbox.next.is_some()) {
            outbox.next = Some(next);
        }
        drop(outbox);
        self.waiting.notify_one();
    }

    /// Ends the connection, which ends both of its threads.
    pub(super) fn close(&self) {
        locked(&self.outbox).closed = true;
        self.line.shutdown();
        self.waiting.notify_all();
    }

    /// Shows the pictures and has `hear` take what the crew does, until the link ends.
    pub(super) fn serve(&self, hear: impl Fn(Said)) {
        std::thread::scope(|scope| {
            let sending = std::thread::Builder::new()
                .name("sim3x cockpit pictures".to_owned())
                .spawn_scoped(scope, || {
                    self.paint().ok();
                    self.close();
                });
            if sending.is_ok() {
                while let Ok(said) = wire::read_said(&mut &self.line) {
                    match said {
                        Some(said) => hear(said),
                        None => self.drawn(),
                    }
                }
            }
            self.close();
        });
    }

    /// The screen is there. A page says so whenever it has drawn a picture.
    fn drawn(&self) {
        let mut outbox = locked(&self.outbox);
        outbox.on_the_way = outbox.on_the_way.saturating_sub(1);
        drop(outbox);
        self.waiting.notify_one();
    }

    fn paint(&self) -> std::io::Result<()> {
        let most = self.line.most_on_the_way();
        let mut before: Arc<Vec<u8>> = Arc::default();
        loop {
            let mut outbox = locked(&self.outbox);
            let next = loop {
                if outbox.closed {
                    return Ok(());
                }
                let full = most.is_some_and(|most| outbox.on_the_way >= most);
                let ready = |next: &mut Next| !(full && matches!(next, Next::Picture(_)));
                if let Some(next) = outbox.next.take_if(ready) {
                    if most.is_some() && matches!(next, Next::Picture(_)) {
                        outbox.on_the_way = outbox.on_the_way.saturating_add(1);
                    }
                    break next;
                }
                outbox = self
                    .waiting
                    .wait(outbox)
                    .unwrap_or_else(PoisonError::into_inner);
            };
            drop(outbox);
            let to = &mut &self.line;
            match next {
                Next::Picture(rgba) => {
                    self.line.show(self.wants, &before, &rgba)?;
                    if most.is_some() {
                        before = rgba;
                    }
                }
                Next::Same => wire::write_same(to)?,
                Next::Dark => wire::write_dark(to)?,
            }
        }
    }
}

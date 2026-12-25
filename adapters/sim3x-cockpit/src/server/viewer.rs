//! One screen in a cockpit, as the panel's program has it.

use std::collections::VecDeque;
use std::net::TcpStream;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use super::line::Line;
use super::locked;
use crate::wire::{self, Told};
use crate::{CockpitError, MOST_TEXTURES, Offer, Ready, Sharing};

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

/// What is sent before any [`Next`], and never left out.
#[derive(Debug)]
enum First {
    Offer(Offer),
    Ready(Ready),
}

#[derive(Debug, Default)]
struct Outbox {
    first: VecDeque<First>,
    next: Option<Next>,
    closed: bool,
    /// Pictures on their way that the screen has not said it drew.
    on_the_way: u8,
}

/// What the cockpit has said about sharing.
#[derive(Debug, Default)]
struct Agreed {
    sharing: Sharing,
    /// Whether a picture waits for a texture.
    awaited: bool,
}

/// A screen that has been greeted.
#[derive(Debug)]
pub(super) struct Viewer {
    line: Line,
    wants: [u32; 2],
    agreed: Mutex<Agreed>,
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
            agreed: Mutex::default(),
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

    pub(super) fn offer(&self, offer: Offer) {
        locked(&self.outbox).first.push_back(First::Offer(offer));
        self.waiting.notify_one();
    }

    /// Sends word of a finished picture, in place of anything older that still waits.
    pub(super) fn show_ready(&self, ready: Ready) {
        let mut outbox = locked(&self.outbox);
        outbox.next = None;
        outbox.first.push_back(First::Ready(ready));
        drop(outbox);
        self.waiting.notify_one();
    }

    /// Keeps what the cockpit told about sharing. Whether the panel should look at it now.
    pub(super) fn note(&self, told: Told) -> bool {
        let mut agreed = locked(&self.agreed);
        let Agreed { sharing, awaited } = &mut *agreed;
        match told {
            Told::Device(device) => sharing.device = Some(device),
            Told::Answer(taken) => sharing.taken = Some(taken),
            // Honest cockpits have no more textures than these.
            Told::Free(texture) if sharing.freed.len() < MOST_TEXTURES => {
                sharing.freed.push(texture);
                return std::mem::take(awaited);
            }
            Told::Free(_) | Told::Here | Told::Said(_) => return false,
        }
        true
    }

    /// Has [`note`](Self::note) say when a texture comes back. Whether one has already.
    pub(super) fn await_texture(&self) -> bool {
        let mut agreed = locked(&self.agreed);
        agreed.awaited = agreed.sharing.freed.is_empty();
        !agreed.awaited
    }

    /// What was told, and each freed texture once.
    pub(super) fn sharing(&self) -> Sharing {
        let sharing = &mut locked(&self.agreed).sharing;
        let freed = std::mem::take(&mut sharing.freed);
        Sharing {
            size: self.wants,
            freed,
            ..sharing.clone()
        }
    }

    /// Ends the connection, which ends both of its threads.
    pub(super) fn close(&self) {
        locked(&self.outbox).closed = true;
        self.line.shutdown();
        self.waiting.notify_all();
    }

    /// Shows the pictures and has `hear` take what the cockpit tells, until the link ends.
    pub(super) fn serve(&self, hear: impl Fn(Told)) {
        std::thread::scope(|scope| {
            let sending = std::thread::Builder::new()
                .name("sim3x cockpit pictures".to_owned())
                .spawn_scoped(scope, || {
                    self.paint().ok();
                    self.close();
                });
            if sending.is_ok() {
                while let Ok(told) = wire::read_told(&mut &self.line) {
                    if told == Told::Here {
                        self.drawn();
                    }
                    hear(told);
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
            let (first, next) = loop {
                if outbox.closed {
                    return Ok(());
                }
                let first = outbox.first.pop_front();
                let full = most.is_some_and(|most| outbox.on_the_way >= most);
                let ready = |next: &mut Next| {
                    first.is_none() && !(full && matches!(next, Next::Picture(_)))
                };
                let next = outbox.next.take_if(ready);
                if most.is_some() && matches!(next, Some(Next::Picture(_))) {
                    outbox.on_the_way = outbox.on_the_way.saturating_add(1);
                }
                if first.is_some() || next.is_some() {
                    break (first, next);
                }
                outbox = self
                    .waiting
                    .wait(outbox)
                    .unwrap_or_else(PoisonError::into_inner);
            };
            drop(outbox);
            let to = &mut &self.line;
            match first {
                Some(First::Offer(offer)) => wire::write_offer(to, &offer)?,
                Some(First::Ready(ready)) => wire::write_ready(to, ready)?,
                None => {}
            }
            match next {
                Some(Next::Picture(rgba)) => {
                    self.line.show(self.wants, &before, &rgba)?;
                    if most.is_some() {
                        before = rgba;
                    }
                }
                Some(Next::Same) => wire::write_same(to)?,
                Some(Next::Dark) => wire::write_dark(to)?,
                None => {}
            }
        }
    }
}

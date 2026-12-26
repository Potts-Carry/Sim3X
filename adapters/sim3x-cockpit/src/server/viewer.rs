//! One screen in a cockpit, as the panel's program has it.

use std::collections::VecDeque;
use std::net::TcpStream;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::line::Line;
use super::locked;
use crate::wire::{self, Told};
use crate::{CockpitError, MOST_TEXTURES, Offer, Ready, Sharing};

/// A screen says something at least twice a second; one this quiet is gone. So is one that
/// takes nothing for as long.
const QUIET: Duration = Duration::from_secs(5);

/// A page says that it is there oftener than this. One that comes back after more was not run
/// for a time, and may have lost what it had drawn.
const AWAY: Duration = Duration::from_millis(1_500);
/// The longest time for which a page is told only what has changed. Then it is sent all of the
/// picture, which mends whatever it may have failed to draw without a word.
const WHOLE: Duration = Duration::from_secs(10);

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
    /// Since when another screen has the place of this one.
    replaced: Option<Instant>,
    /// Pictures on their way that the screen has not said it drew.
    on_the_way: u8,
    /// When the screen last said that it is there.
    here: Option<Instant>,
    /// The screen was away, and is to be sent all of the picture.
    came_back: bool,
}

impl Outbox {
    /// The screen says `now` that it is there, or that it has drawn a picture.
    fn note_here(&mut self, now: Instant) {
        self.on_the_way = self.on_the_way.saturating_sub(1);
        let before = self.here.replace(now);
        self.came_back |= before.is_some_and(|before| now.duration_since(before) > AWAY);
    }
}

/// What a page has been sent, from which it is told only the changes.
#[derive(Debug, Default)]
struct Sent {
    picture: Arc<Vec<u8>>,
    /// When all of a picture was last sent.
    whole: Option<Instant>,
}

impl Sent {
    /// What to send a page in place of `next`, and from which picture it is told the changes:
    /// from an empty one if all of it is to go.
    fn page_next(&mut self, next: Next, came_back: bool, now: Instant) -> (Next, Arc<Vec<u8>>) {
        let is_due = came_back
            || self
                .whole
                .is_none_or(|whole| now.duration_since(whole) >= WHOLE);
        let next = match next {
            // The page has nothing of a picture that stands still but what it was sent.
            Next::Same if is_due && !self.picture.is_empty() => {
                Next::Picture(Arc::clone(&self.picture))
            }
            next => next,
        };
        let Next::Picture(rgba) = &next else {
            return (next, Arc::default());
        };
        let mut before = std::mem::replace(&mut self.picture, Arc::clone(rgba));
        if is_due {
            self.whole = Some(now);
            before = Arc::default();
        }
        (next, before)
    }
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
    /// Whether a page is sent parts without a pixel that lets the one before be seen.
    opaque: bool,
}

impl Viewer {
    pub(super) fn greet(stream: TcpStream, opaque: bool) -> Result<Self, CockpitError> {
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
            opaque,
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

    /// Whether a page that was away has said something, and has not been sent anything yet.
    #[cfg(all(test, feature = "page"))]
    pub(super) fn has_come_back(&self) -> bool {
        locked(&self.outbox).came_back
    }

    /// Ends the connection, which ends both of its threads.
    pub(super) fn close(&self) {
        locked(&self.outbox).closed = true;
        self.line.shutdown();
        self.waiting.notify_all();
    }

    /// Has the screen be told that another has its place, and then ends the connection. The
    /// thread that sends does it: a screen that takes nothing holds up nobody else.
    pub(super) fn replace(&self) {
        locked(&self.outbox).replaced = Some(Instant::now());
        self.waiting.notify_all();
    }

    /// Whether another has had its place for so long that it is no longer waited for.
    fn is_over(&self) -> bool {
        let replaced = locked(&self.outbox).replaced;
        replaced.is_some_and(|since| since.elapsed() >= QUIET)
    }

    /// Shows the pictures and has `hear` take what the cockpit tells, until the link ends.
    pub(super) fn serve(&self, hear: impl Fn(Told)) {
        std::thread::scope(|scope| {
            let sending = std::thread::Builder::new()
                .name("sim3x cockpit pictures".to_owned())
                .spawn_scoped(scope, || {
                    self.paint().ok();
                    let is_replaced = locked(&self.outbox).replaced.is_some();
                    // A screen that is told ends the link itself. If we did, the word could be
                    // lost on the way.
                    if !(is_replaced && self.line.say_replaced()) {
                        self.close();
                    }
                });
            if sending.is_ok() {
                while let Ok(told) = wire::read_told(&mut &self.line) {
                    if told == Told::Here {
                        self.drawn();
                    }
                    hear(told);
                    if self.is_over() {
                        break;
                    }
                }
            }
            self.close();
        });
    }

    /// The screen is there. A page says so whenever it has drawn a picture.
    fn drawn(&self) {
        let mut outbox = locked(&self.outbox);
        outbox.note_here(Instant::now());
        drop(outbox);
        self.waiting.notify_one();
    }

    fn paint(&self) -> std::io::Result<()> {
        let is_page = self.line.most_on_the_way().is_some();
        let mut sent = Sent::default();
        loop {
            let Some((first, next, came_back)) = self.next_blocking() else {
                return Ok(());
            };
            let to = &mut &self.line;
            match first {
                Some(First::Offer(offer)) => wire::write_offer(to, &offer)?,
                Some(First::Ready(ready)) => wire::write_ready(to, ready)?,
                None => {}
            }
            let Some(next) = next else { continue };
            let (next, before) = if is_page {
                let sending = sent.page_next(next, came_back, Instant::now());
                if matches!(sending.0, Next::Picture(_)) {
                    let mut outbox = locked(&self.outbox);
                    outbox.on_the_way = outbox.on_the_way.saturating_add(1);
                }
                sending
            } else {
                (next, Arc::default())
            };
            match next {
                Next::Picture(rgba) => {
                    self.line.show(self.wants, &before, &rgba, self.opaque)?;
                }
                Next::Same => wire::write_same(to)?,
                Next::Dark => wire::write_dark(to)?,
            }
        }
    }

    /// Waits for something to send, and whether the screen has come back since the last
    /// picture. Gives nothing once the link is closed
    /// or another screen has the place.
    fn next_blocking(&self) -> Option<(Option<First>, Option<Next>, bool)> {
        let most = self.line.most_on_the_way();
        let mut outbox = locked(&self.outbox);
        loop {
            if outbox.closed || outbox.replaced.is_some() {
                return None;
            }
            let first = outbox.first.pop_front();
            let full = most.is_some_and(|most| outbox.on_the_way >= most);
            let ready =
                |next: &mut Next| first.is_none() && !(full && matches!(next, Next::Picture(_)));
            let next = outbox.next.take_if(ready);
            if first.is_some() || next.is_some() {
                // Word that nothing is shown leaves the page still to be sent a picture.
                let shows = matches!(next, Some(Next::Picture(_) | Next::Same));
                let came_back = shows && std::mem::take(&mut outbox.came_back);
                return Some((first, next, came_back));
            }
            outbox = self
                .waiting
                .wait(outbox)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(test)]
mod tests;

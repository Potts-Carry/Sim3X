//! The panel's end: sends the pictures, and hears what the crew does.

mod line;
#[cfg(feature = "page")]
mod page;
mod pieces;
#[cfg(test)]
mod tests;
mod viewer;

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::wire::Told;
use crate::{CockpitError, Offer, Ready, Said, Sharing};
use viewer::{Next, Viewer};

/// How often it is looked whether a cockpit calls.
const LOOK: Duration = Duration::from_millis(50);
/// The longest time for which an unchanged picture goes without a word.
const VOUCH: Duration = Duration::from_millis(250);
/// The most things heard that are kept for the panel.
const MOST_HEARD: usize = 1_024;

/// What came from a cockpit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Heard {
    /// The crew did this.
    Said(Said),
    /// The screen is gone, and any finger on it.
    Left,
}

struct Shared {
    stop: AtomicBool,
    /// Whether a page is sent parts that hide all under them.
    opaque: AtomicBool,
    /// Called when something was heard.
    bell: Box<dyn Fn() + Send + Sync>,
    /// The cockpit shown to, and the number of its call. The number stays when it leaves.
    viewer: Mutex<(Option<Arc<Viewer>>, u32)>,
    /// Each with when it came.
    heard: Mutex<Vec<(Instant, Heard)>>,
    turned_away: Mutex<TurnedAway>,
}

/// A cockpit of another version, which calls again and again.
#[derive(Debug, Default)]
struct TurnedAway {
    /// The version of the last one, until one is let in.
    version: Option<u16>,
    /// What has not been told of it yet.
    news: Option<CockpitError>,
}

impl TurnedAway {
    /// Takes why a cockpit could not be let in, and tells whether that is news.
    fn take(&mut self, error: CockpitError) -> bool {
        let CockpitError::OtherVersion { other, .. } = error else {
            return false;
        };
        let is_news = self.version.replace(other) != Some(other);
        if is_news {
            self.news = Some(error);
        }
        is_news
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    fn keep(&self, heard: Heard) {
        let mut all = locked(&self.heard);
        if all.len() < MOST_HEARD {
            all.push((Instant::now(), heard));
        }
    }

    /// Hears `viewer`, if no other has its place.
    fn hear(&self, viewer: &Arc<Viewer>, heard: Heard) {
        let mut shown_to = locked(&self.viewer);
        let has_place = shown_to.0.as_ref();
        if !has_place.is_some_and(|now| Arc::ptr_eq(now, viewer)) {
            return;
        }
        if heard == Heard::Left {
            shown_to.0 = None;
        }
        // Before another can take the place, or its finger would be lifted by this one's leaving.
        self.keep(heard);
        drop(shown_to);
        (self.bell)();
    }

    /// Gives `viewer`, which came with the call of this `number`, the place, unless a later
    /// call has or had it. Whichever of the two loses is told so. Nothing is given once the
    /// server ends.
    fn place(&self, viewer: &Arc<Viewer>, number: u32) -> bool {
        let mut shown_to = locked(&self.viewer);
        if self.stop.load(Ordering::Relaxed) {
            return false;
        }
        if is_later(shown_to.1, number) {
            viewer.replace();
            return true;
        }
        let before = shown_to.0.replace(Arc::clone(viewer));
        shown_to.1 = number;
        if let Some(before) = before {
            before.replace();
            self.keep(Heard::Left);
            drop(shown_to);
            (self.bell)();
        }
        true
    }

    /// Remembers why a cockpit was not let in.
    fn turn_away(&self, error: CockpitError) {
        let is_news = locked(&self.turned_away).take(error);
        if is_news {
            (self.bell)();
        }
    }
}

/// Whether call `one` came after the `other`, however many there have been.
const fn is_later(one: u32, other: u32) -> bool {
    let ahead = one.wrapping_sub(other);
    ahead != 0 && ahead <= u32::MAX / 2
}

/// Shows pictures to the screen in a cockpit on this computer. The screen that called last is
/// the one shown to: a screen ends its call before the next one, so its living call is always
/// the latest of its own.
pub struct Server {
    shared: Arc<Shared>,
    address: SocketAddr,
    accepting: Option<JoinHandle<()>>,
    /// The picture sent last, to which screen, and when it was last spoken of.
    last: Arc<Vec<u8>>,
    last_to: Option<u32>,
    spoke: Option<Instant>,
}

impl std::fmt::Debug for Server {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Server")
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}

impl Server {
    /// Waits for a cockpit at `address`, which must be this computer's alone: whoever reaches
    /// it can work the panel. Whenever something was [`heard`](Self::heard) `bell` is called, on
    /// a thread of the server.
    ///
    /// # Errors
    ///
    /// When the address can be reached from outside or cannot be listened on.
    pub fn listen(
        address: SocketAddr,
        bell: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, CockpitError> {
        if !address.ip().is_loopback() {
            return Err(CockpitError::NotLocal(address));
        }
        let failed = |source| CockpitError::Listen { address, source };
        let listener = TcpListener::bind(address).map_err(failed)?;
        listener.set_nonblocking(true).map_err(failed)?;
        let address = listener.local_addr().map_err(failed)?;
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            opaque: AtomicBool::new(false),
            bell: Box::new(bell),
            viewer: Mutex::default(),
            heard: Mutex::default(),
            turned_away: Mutex::default(),
        });
        let theirs = Arc::clone(&shared);
        let accepting = std::thread::Builder::new()
            .name("sim3x cockpit".to_owned())
            .spawn(move || accept(&listener, &theirs))
            .map_err(CockpitError::Thread)?;
        Ok(Self {
            shared,
            address,
            accepting: Some(accepting),
            last: Arc::default(),
            last_to: None,
            spoke: None,
        })
    }

    /// Has the page of an instrument that calls from now on be sent parts of the picture that
    /// hide all under them, for a page engine that does not draw others rightly. They are
    /// larger; the picture is the same.
    pub fn send_opaque(&self) {
        self.shared.opaque.store(true, Ordering::Relaxed);
    }

    /// Where it waits.
    #[must_use]
    pub const fn address(&self) -> SocketAddr {
        self.address
    }

    /// The size of the picture that a cockpit asks for, while there is one.
    #[must_use]
    pub fn wanted(&self) -> Option<[u32; 2]> {
        let viewer = locked(&self.shared.viewer);
        viewer.0.as_ref().map(|viewer| viewer.wants())
    }

    /// What was heard since this was last called, each with when it came: a panel that is late
    /// cannot know otherwise how long a key was held.
    #[must_use]
    pub fn heard(&self) -> Vec<(Instant, Heard)> {
        std::mem::take(&mut locked(&self.shared.heard))
    }

    /// That a cockpit of another version has called, which is not let in. It calls every other
    /// second, and is told of once.
    #[must_use]
    pub fn turned_away(&self) -> Option<CockpitError> {
        locked(&self.shared.turned_away).news.take()
    }

    /// What the cockpit has said about sharing textures, while there is one. Each texture it
    /// has done with is told of once. The bell rings for all of it but the textures, for which
    /// it rings only if a picture [waits](Self::await_texture).
    #[must_use]
    pub fn sharing(&self) -> Option<Sharing> {
        let (viewer, cockpit) = locked(&self.shared.viewer).clone();
        viewer.map(|viewer| Sharing {
            cockpit,
            ..viewer.sharing()
        })
    }

    /// Has the bell ring once when the cockpit has done with a texture. Without a picture that
    /// waits for it that is no reason to draw: each picture would bring about the next.
    pub fn await_texture(&self, cockpit: u32) {
        if self
            .is_shown_to(cockpit)
            .is_some_and(|viewer| viewer.await_texture())
        {
            (self.shared.bell)();
        }
    }

    /// Offers textures of the size that is [`wanted`](Self::wanted) to `cockpit`, unless
    /// another has taken its place.
    pub fn offer(&self, cockpit: u32, offer: Offer) {
        if let Some(viewer) = self.is_shown_to(cockpit) {
            viewer.offer(offer);
        }
    }

    /// Shows `cockpit` the picture that is finished in one of the textures it has taken.
    pub fn show_ready(&mut self, cockpit: u32, ready: Ready) {
        if let Some(viewer) = self.is_shown_to(cockpit) {
            // One through main memory that is the same as the last of those is new again.
            self.last_to = None;
            self.spoke = Some(Instant::now());
            viewer.show_ready(ready);
        }
    }

    fn is_shown_to(&self, cockpit: u32) -> Option<Arc<Viewer>> {
        let (viewer, number) = locked(&self.shared.viewer).clone();
        viewer.filter(|_| number == cockpit)
    }

    /// Shows the picture with these rows of pixels, the top one first, or with `None` nothing.
    /// It must be of the size that is [`wanted`](Self::wanted), or it is not sent. This is to be
    /// called at least once a second: it also says that the picture is the present one.
    pub fn show(&mut self, rgba: Option<&[u8]>) {
        let (viewer, number) = locked(&self.shared.viewer).clone();
        let Some(viewer) = viewer else {
            self.last_to = None;
            return;
        };
        let Some(rgba) = rgba else {
            self.last_to = None;
            if self.is_due() {
                viewer.send(Next::Dark);
            }
            return;
        };
        let [width, height] = viewer.wants().map(|side| side as usize);
        if rgba.len() != width * height * 4 {
            return;
        }
        if self.last_to != Some(number) || *self.last != rgba {
            // The one before is no longer read once the screen has it, and is written over.
            match Arc::get_mut(&mut self.last) {
                Some(last) => {
                    last.clear();
                    last.extend_from_slice(rgba);
                }
                None => self.last = Arc::new(rgba.to_vec()),
            }
            self.last_to = Some(number);
            self.spoke = Some(Instant::now());
            viewer.send(Next::Picture(Arc::clone(&self.last)));
        } else if self.is_due() {
            viewer.send(Next::Same);
        }
    }

    fn is_due(&mut self) -> bool {
        let due = self.spoke.is_none_or(|spoke| spoke.elapsed() >= VOUCH);
        if due {
            self.spoke = Some(Instant::now());
        }
        due
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(viewer) = locked(&self.shared.viewer).0.take() {
            viewer.close();
        }
        if let Some(accepting) = self.accepting.take() {
            accepting.join().ok();
        }
    }
}

/// Lets in whoever calls, until the server ends.
fn accept(listener: &TcpListener, shared: &Arc<Shared>) {
    let mut number = 0_u32;
    while !shared.stop.load(Ordering::Relaxed) {
        let Ok((stream, _)) = listener.accept() else {
            std::thread::sleep(LOOK);
            continue;
        };
        // In the order they came, whichever is attended to first.
        number = number.wrapping_add(1);
        let theirs = Arc::clone(shared);
        // Without a thread the cockpit is not let in, and calls again.
        std::thread::Builder::new()
            .name("sim3x cockpit hands".to_owned())
            .spawn(move || attend(stream, number, &theirs))
            .ok();
    }
}

/// Greets the cockpit on `stream`, shows it the pictures and hears it until it leaves.
fn attend(stream: TcpStream, number: u32, shared: &Shared) {
    let opaque = shared.opaque.load(Ordering::Relaxed);
    let viewer = match Viewer::greet(stream, opaque) {
        Ok(viewer) => Arc::new(viewer),
        Err(error) => return shared.turn_away(error),
    };
    locked(&shared.turned_away).version = None;
    if !shared.place(&viewer, number) {
        return;
    }
    viewer.serve(|told| match told {
        Told::Here => {}
        Told::Said(said) => shared.hear(&viewer, Heard::Said(said)),
        told => {
            if viewer.note(told) {
                (shared.bell)();
            }
        }
    });
    shared.hear(&viewer, Heard::Left);
}

//! The simulator's end: takes the pictures, and says what the crew did.

#[cfg(test)]
mod tests;

use std::io::ErrorKind;
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::handover::Handover;
use crate::wire::{self, Shown, Told};
use crate::{Came, CockpitError, Device, Glass, MOST_TEXTURES, Picture, Said};

/// How long the screen waits for the panel's program before it looks whether it is to end. The
/// simulator waits this long at most when it ends.
const PATIENCE: Duration = Duration::from_millis(500);
/// The time between two calls to a program that does not answer.
const CALL_AGAIN: Duration = Duration::from_secs(1);
/// The time between two signs of life.
const HERE: Duration = Duration::from_millis(500);
/// A program that does not answer a call or shows nothing for this long is gone, and is called
/// again.
const QUIET: Duration = Duration::from_secs(10);

enum Order {
    Tell(Told),
    /// This is told again in every link.
    Name(Device),
    Stop,
}

#[derive(Debug, Default)]
struct Shared {
    handover: Handover,
    linked: AtomicBool,
    came: Mutex<Came>,
    /// Why there is no link, until somebody asks.
    news: Mutex<Option<CockpitError>>,
}

impl Shared {
    fn come(&self, work: impl FnOnce(&mut Came)) {
        work(&mut self.came.lock().unwrap_or_else(PoisonError::into_inner));
    }
}

/// A screen in the cockpit. It looks for the panel's program for as long as it lives.
#[derive(Debug)]
pub struct Screen {
    shared: Arc<Shared>,
    orders: Sender<Order>,
    thread: Option<JoinHandle<()>>,
}

impl Screen {
    /// A screen that shows pictures of `size` pixels from the program at `address`.
    ///
    /// # Errors
    ///
    /// When no thread can be started.
    pub fn open(address: SocketAddr, size: [u32; 2]) -> Result<Self, CockpitError> {
        let shared = Arc::<Shared>::default();
        let (orders, taken) = channel();
        let theirs = Arc::clone(&shared);
        let thread = std::thread::Builder::new()
            .name("sim3x cockpit screen".to_owned())
            .spawn(move || run(address, size, &theirs, &taken))
            .map_err(CockpitError::Thread)?;
        Ok(Self {
            shared,
            orders,
            thread: Some(thread),
        })
    }

    /// What to show now. This never waits.
    #[must_use]
    pub fn look(&self) -> Glass {
        self.shared.handover.look(Instant::now())
    }

    /// Whether there is a present picture. This never waits, and leaves a new one for
    /// [`look`](Self::look).
    #[must_use]
    pub fn is_live(&self) -> bool {
        self.shared.handover.is_live(Instant::now())
    }

    /// Gives back the memory of a picture that is on the screen. This never waits.
    pub fn give_back(&self, picture: Picture) {
        self.shared.handover.give_back(picture);
    }

    /// Tells the panel what the crew did. This never waits; without a link it is forgotten.
    pub fn say(&self, said: Said) {
        self.tell(Told::Said(said));
    }

    fn tell(&self, told: Told) {
        if self.is_linked() {
            // It fails only once the thread has ended, and then nobody listens.
            self.orders.send(Order::Tell(told)).ok();
        }
    }

    /// Tells the panel, in this link and all to come, that textures of `device` can be opened
    /// here. This never waits.
    pub fn name_device(&self, device: Device) {
        self.orders.send(Order::Name(device)).ok();
    }

    /// What has come about textures since the last call, for the draw call to do first of all.
    /// This never waits.
    #[must_use]
    pub fn came(&self) -> Came {
        let came = self.shared.came.try_lock();
        came.map(|mut came| std::mem::take(&mut *came))
            .unwrap_or_default()
    }

    /// Tells the panel whether the textures it offered are open. This never waits.
    pub fn answer(&self, taken: bool) {
        self.tell(Told::Answer(taken));
    }

    /// Tells the panel that nothing reads `texture` any more. This never waits.
    pub fn free(&self, texture: u8) {
        self.tell(Told::Free(texture));
    }

    /// Whether the panel's program is there.
    #[must_use]
    pub fn is_linked(&self) -> bool {
        self.shared.linked.load(Ordering::Relaxed)
    }

    /// Why the last link or the last call failed, once for each time.
    #[must_use]
    pub fn take_news(&self) -> Option<CockpitError> {
        self.shared.news.try_lock().ok()?.take()
    }
}

impl Drop for Screen {
    /// Waits for the thread: the code it runs is unloaded with the plugin.
    fn drop(&mut self) {
        self.orders.send(Order::Stop).ok();
        if let Some(thread) = self.thread.take() {
            thread.join().ok();
        }
    }
}

fn run(address: SocketAddr, size: [u32; 2], shared: &Shared, orders: &Receiver<Order>) {
    let mut device = None;
    loop {
        let ended = link(address, size, shared, (orders, &mut device));
        shared.linked.store(false, Ordering::Relaxed);
        shared.handover.darken();
        shared.come(|came| {
            *came = Came {
                ended: true,
                ..Came::default()
            }
        });
        let Err(error) = ended else {
            return;
        };
        *shared.news.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
        let again = Instant::now() + CALL_AGAIN;
        loop {
            match orders.recv_timeout(again.saturating_duration_since(Instant::now())) {
                // It was meant for a panel that is gone.
                Ok(Order::Tell(_)) => {}
                Ok(Order::Name(named)) => device = Some(named),
                Err(RecvTimeoutError::Timeout) => break,
                Ok(Order::Stop) | Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

/// Calls the program and shows what it sends; `Ok` when the screen is to end.
fn link(
    address: SocketAddr,
    size: [u32; 2],
    shared: &Shared,
    (orders, device): (&Receiver<Order>, &mut Option<Device>),
) -> Result<(), CockpitError> {
    let mut stream = TcpStream::connect_timeout(&address, PATIENCE)?;
    stream.set_nodelay(true)?;
    stream.set_write_timeout(Some(PATIENCE))?;
    stream.set_read_timeout(Some(PATIENCE))?;
    wire::greet(&mut stream, size)?;
    if !answered(&stream, (orders, &mut *device))? {
        return Ok(());
    }
    wire::greeted(&mut stream)?;
    stream.set_read_timeout(Some(QUIET))?;
    shared.linked.store(true, Ordering::Relaxed);
    let over = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let watching = std::thread::Builder::new()
            .name("sim3x cockpit pictures".to_owned())
            .spawn_scoped(scope, || {
                let ended = watch(&stream, size, shared);
                over.store(true, Ordering::Relaxed);
                ended
            })
            .map_err(CockpitError::Thread)?;
        let told = tell(&stream, (orders, device), &over);
        stream.shutdown(Shutdown::Both).ok();
        let watched = watching.join().unwrap_or(Ok(()));
        match told {
            Ok(true) => Ok(()),
            Ok(false) => watched,
            Err(error) => Err(error),
        }
    })
}

/// Waits until the program answers the call: on a busy computer that may take it a while, and
/// another call would only be one more for it to answer. `false` when the screen is to end.
fn answered(
    stream: &TcpStream,
    (orders, device): (&Receiver<Order>, &mut Option<Device>),
) -> Result<bool, CockpitError> {
    let called = Instant::now();
    loop {
        match stream.peek(&mut [0]) {
            Ok(_) => return Ok(true),
            Err(error) if !waits(error.kind()) || called.elapsed() >= QUIET => {
                return Err(error.into());
            }
            Err(_) => {}
        }
        loop {
            match orders.try_recv() {
                // Nobody is there yet to be told.
                Ok(Order::Tell(_)) => {}
                Ok(Order::Name(named)) => *device = Some(named),
                Err(TryRecvError::Empty) => break,
                Ok(Order::Stop) | Err(TryRecvError::Disconnected) => return Ok(false),
            }
        }
    }
}

const fn waits(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
    )
}

/// Hands over the pictures that come, until the link ends.
fn watch(mut stream: &TcpStream, size: [u32; 2], shared: &Shared) -> Result<(), CockpitError> {
    let mut next = Picture::default();
    let mut offered = 0;
    loop {
        let shown = wire::read_shown(&mut stream, &mut next)?;
        let now = Instant::now();
        match shown {
            Shown::Picture if next.size() == size => next = shared.handover.put(next, now),
            Shown::Picture => {
                return Err(CockpitError::Foreign(
                    "a picture is not of the size asked for",
                ));
            }
            Shown::Same => shared.handover.vouch(now),
            Shown::Dark => shared.handover.darken(),
            Shown::Offer(offer) => {
                offered = offer.textures.len();
                shared.come(|came| came.offer = Some(offer));
            }
            Shown::Ready(ready) => {
                let mut full = usize::from(ready.texture) >= offered;
                // First, or a draw call between the two would go on to an older picture.
                shared.handover.overtake(now);
                shared.come(|came| {
                    // None comes twice before it was freed, so there are never more than these.
                    full |= came.ready.len() >= MOST_TEXTURES;
                    if !full {
                        came.ready.push(ready);
                    }
                });
                if full {
                    return Err(CockpitError::Foreign("a picture is in no texture of ours"));
                }
            }
        }
    }
}

/// Passes on what the crew does; `true` when the screen is to end, `false` when the link is
/// over.
fn tell(
    mut stream: &TcpStream,
    (orders, device): (&Receiver<Order>, &mut Option<Device>),
    over: &AtomicBool,
) -> Result<bool, CockpitError> {
    if let Some(device) = *device {
        wire::write_told(&mut stream, Told::Device(device))?;
    }
    while !over.load(Ordering::Relaxed) {
        let told = match orders.recv_timeout(HERE) {
            Ok(Order::Tell(told)) => told,
            Ok(Order::Name(named)) => {
                *device = Some(named);
                Told::Device(named)
            }
            Err(RecvTimeoutError::Timeout) => Told::Here,
            Ok(Order::Stop) | Err(RecvTimeoutError::Disconnected) => return Ok(true),
        };
        wire::write_told(&mut stream, told)?;
    }
    Ok(false)
}

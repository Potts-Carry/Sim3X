//! The way between the Sim3X panel and a screen inside a simulator's own cockpit.
//!
//! What draws in the cockpit is loaded into the simulator, where a fault would take the
//! simulator down. So nothing of the avionics is there: the panel is drawn by a program of its
//! own, whose [`Server`] sends the picture over a socket of this computer, and the plugin in the
//! simulator has a [`Screen`] that takes it. Touches, the mouse wheel and the knobs of the
//! cockpit go the other way as [`Said`]. Where both can have the same memory on the graphics
//! processor, the picture stays there, and the socket only says [which one](Ready) is finished.
//!
//! The simulator's frame never waits: the socket belongs to a thread of the [`Screen`], and
//! [`Screen::look`] only tries a lock. A picture nobody has vouched for lately is no longer
//! shown, since an old one must not pass for the present.

mod contained;
mod error;
mod hand;
mod handover;
mod said;
mod screen;
mod server;
mod share;
mod tally;
mod wire;
pub mod xplane;

pub use contained::contained;
pub use error::CockpitError;
pub use hand::Hand;
pub use handover::{Glass, Picture, STALE};
pub use said::{Control, Phase, Said, Worked};
pub use screen::Screen;
pub use server::{Heard, Server};
pub use share::{Came, Device, MOST_TEXTURES, Offer, Ready, Sharing, Texture};
pub use tally::Tally;

/// The port of this computer where the panel's program waits for a cockpit.
pub const DEFAULT_PORT: u16 = 46_430;

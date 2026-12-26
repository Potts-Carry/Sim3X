//! What the radios of several units have in common, whichever unit they are in.
//!
//! The steps of a double knob through the channels, a channel in use with the one waiting
//! ([`Pair`]), keys that do something else when they are held ([`Press`]), talk keys that are
//! ignored after a while ([`TalkKey`]) and the names of stations by their Morse code
//! ([`Decoder`]). What differs between the units, above all their times, is handed in. Nothing
//! here has a clock: whoever steps a unit says how much time went by.
#![no_std]

mod channels;
mod ident;
mod pair;
mod press;
mod talk;

pub use channels::{com_by_channel, com_by_megahertz, nav_by_channel, nav_by_megahertz};
pub use ident::Decoder;
pub use pair::Pair;
pub use press::Press;
pub use talk::TalkKey;

//! The navigator beside the display, as a unit of its own.
//!
//! [`Navigator`] is the whole unit in one value: a copy goes on as the original does. Its owner
//! tells it with [`Navigator::step`] what reaches it and how much time has gone by, and works
//! its keys and the places on its picture with [`Navigator::act`]. It has no other source: it
//! reads no clock, and what nobody tells it is missing and never zero.
//!
//! What stands on its screen is [`Navigator::screen`], as fields with their words and colours
//! and not as a picture. To the lines it gives [`Navigator::position`],
//! [`Navigator::course_output`] and [`Navigator::has_unread_message`].
//!
//! Identifiers such as `NPW-001` name the requirements this follows, which were made from
//! 190-01004-03 Rev. P. Where a comment says "assumed", no document that was searched settles
//! the point. The names of the product and what stands in its start picture come from its
//! [`Setup`].
//!
//! Not in it yet: the radios, the setup pages, and all that needs a plan or a map, dead
//! reckoning among it.
#![no_std]

mod action;
mod database;
mod day;
mod elapsed;
mod front;
mod fuel;
mod home;
mod inputs;
mod keys;
mod memory;
mod message;
mod navigator;
mod number;
mod output;
mod pages;
mod position;
mod scroll;
mod setup;
mod text;
mod times;
mod view;
mod work;

#[cfg(test)]
mod tests;

pub use action::{Action, Key, Touch};
pub use database::{Card, DATABASES, Database, DatabaseKind, Databases};
pub use day::Day;
pub use front::{Edge, Part, SCREEN};
pub use fuel::{Fuel, FuelDensity, FuelField, FuelUnit};
pub use home::HomeKey;
pub use inputs::{ComFaults, Faults, InnerCardFault, Inputs, ReceiverFaults};
pub use memory::Memory;
pub use message::{Message, Named};
pub use navigator::Navigator;
pub use number::NumberEntry;
pub use output::{CourseOutput, ToFrom};
pub use position::{Loss, Navigation, Satellites};
pub use scroll::ScrollKeys;
pub use setup::{Product, Setup};
pub use text::Text;
pub use view::*;

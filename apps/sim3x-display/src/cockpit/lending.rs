//! Which way the next picture goes to the cockpit: through main memory, or in one of the
//! textures that the cockpit has opened.
//!
//! Main memory is where every link begins, and what is left whenever there is nothing better.

use std::time::{Duration, Instant};

use sim3x_cockpit::{Device, Ready, Sharing};
use tracing::info;

/// How long the cockpit may have all the textures before pictures go through main memory again.
/// It gives none back while the simulator does not draw the screen: it is paused, or another
/// view is chosen. The first picture that is drawn then is one of these and no old one.
const PATIENCE: Duration = Duration::from_millis(250);

/// The way of the next picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Turn {
    /// Through main memory.
    Memory,
    /// The same, and textures are to be offered to this cockpit.
    Offer(u32),
    /// In a texture of this cockpit.
    Into(u32, Ready),
    /// None is drawn: this cockpit has all the textures, but not for long.
    Wait(u32),
}

/// How far a cockpit and the panel have agreed.
#[derive(Debug, Default)]
enum State {
    #[default]
    Begun,
    /// So many textures were offered.
    Offered(u8),
    Taken(u8),
    /// It stays with main memory.
    Over,
}

/// What is agreed with the cockpit that is shown to.
#[derive(Debug, Default)]
pub(super) struct Lending {
    cockpit: u32,
    state: State,
    /// Those the cockpit has done with, the oldest first.
    free: Vec<u8>,
    /// The number of the picture shown last.
    number: u64,
    /// Since when there has been no free texture.
    waits: Option<Instant>,
}

impl Lending {
    /// The way of the next picture at `now`, by what the cockpit has said. `own` is the graphics
    /// processor the panel is drawn on, if its textures can be lent.
    pub(super) fn turn(&mut self, sharing: Sharing, own: Option<Device>, now: Instant) -> Turn {
        if self.cockpit != sharing.cockpit {
            *self = Self {
                cockpit: sharing.cockpit,
                ..Self::default()
            };
        }
        match (&self.state, sharing.taken) {
            (State::Begun, _) => return self.begin(sharing.device, own),
            (State::Offered(count), Some(true)) => {
                self.free = (0..*count).collect();
                self.state = State::Taken(*count);
            }
            (State::Offered(_) | State::Taken(_), Some(false)) => {
                info!(
                    "the cockpit does not open the textures: the picture goes through main memory"
                );
                self.state = State::Over;
            }
            _ => {}
        }
        let State::Taken(count) = self.state else {
            return Turn::Memory;
        };
        for texture in sharing.freed {
            if texture < count && !self.free.contains(&texture) {
                self.free.push(texture);
            }
        }
        if self.free.is_empty() {
            let waits = *self.waits.get_or_insert(now);
            return if now.saturating_duration_since(waits) < PATIENCE {
                Turn::Wait(self.cockpit)
            } else {
                Turn::Memory
            };
        }
        self.waits = None;
        self.number = self.number.wrapping_add(1);
        let ready = Ready {
            texture: self.free.remove(0),
            number: self.number,
        };
        Turn::Into(self.cockpit, ready)
    }

    fn begin(&mut self, theirs: Option<Device>, own: Option<Device>) -> Turn {
        match (theirs, own) {
            (Some(theirs), Some(own)) if theirs == own => Turn::Offer(self.cockpit),
            (Some(_), _) => {
                info!(
                    "the cockpit is drawn on another graphics processor, or this one cannot lend \
                     textures: the picture goes through main memory"
                );
                self.state = State::Over;
                Turn::Memory
            }
            (None, _) => Turn::Memory,
        }
    }

    /// Notes that so many textures were offered, or with 0 that none can be.
    pub(super) fn offered(&mut self, count: u8) {
        self.state = match count {
            0 => State::Over,
            count => State::Offered(count),
        };
    }

    /// Stays with main memory for as long as this cockpit is there.
    pub(super) fn give_up(&mut self) {
        self.state = State::Over;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: Device = [1; 16];

    fn said(taken: Option<bool>, freed: &[u8]) -> Sharing {
        Sharing {
            cockpit: 1,
            size: [4, 3],
            device: Some(OWN),
            taken,
            freed: freed.to_vec(),
        }
    }

    fn into(texture: u8, number: u64) -> Turn {
        Turn::Into(1, Ready { texture, number })
    }

    /// One whose cockpit has taken three textures.
    fn taken(now: Instant) -> Lending {
        let mut lending = Lending::default();
        assert_eq!(
            lending.turn(said(None, &[]), Some(OWN), now),
            Turn::Offer(1)
        );
        lending.offered(3);
        // The picture goes on as before until there is an answer.
        assert_eq!(lending.turn(said(None, &[]), Some(OWN), now), Turn::Memory);
        lending
    }

    #[test]
    fn each_texture_is_drawn_into_once_until_it_is_back() {
        let now = Instant::now();
        let mut lending = taken(now);
        let mut turn = |freed: &[u8]| lending.turn(said(Some(true), freed), Some(OWN), now);
        assert_eq!(
            [turn(&[]), turn(&[]), turn(&[])],
            [into(0, 1), into(1, 2), into(2, 3)]
        );
        assert_eq!(turn(&[]), Turn::Wait(1));
        // One that is not ours, and one that comes back twice.
        assert_eq!(turn(&[7, 1, 1]), into(1, 4));
        assert_eq!(turn(&[]), Turn::Wait(1));
    }

    #[test]
    fn while_the_cockpit_draws_nothing_new_pictures_go_through_main_memory() {
        let now = Instant::now();
        let mut lending = taken(now);
        let mut turn = |freed: &[u8], after: u64| {
            let at = now + Duration::from_millis(after);
            lending.turn(said(Some(true), freed), Some(OWN), at)
        };
        for number in 1..=3 {
            assert_eq!(turn(&[], 0), into(number as u8 - 1, number));
        }
        assert_eq!(turn(&[], 40), Turn::Wait(1));
        assert_eq!(turn(&[], 280), Turn::Wait(1));
        assert_eq!(turn(&[], 300), Turn::Memory);
        assert_eq!(turn(&[], 60_000), Turn::Memory);
        // It draws again, and the next one stays with the graphics processor.
        assert_eq!(turn(&[0, 1], 60_040), into(0, 4));
        assert_eq!(turn(&[], 60_080), into(1, 5));
        assert_eq!(turn(&[], 60_120), Turn::Wait(1));
    }

    #[test]
    fn it_stays_with_main_memory_where_nothing_can_be_shared() {
        let now = Instant::now();
        let unnamed = Sharing {
            device: None,
            ..said(None, &[])
        };
        let other = Some([2; 16]);
        for (sharing, own) in [
            (unnamed, Some(OWN)),
            (said(None, &[]), other),
            (said(None, &[]), None),
        ] {
            let mut lending = Lending::default();
            for _ in 0..3 {
                assert_eq!(lending.turn(sharing.clone(), own, now), Turn::Memory);
            }
        }
        // None could be made, or the cockpit opened none.
        let mut lending = Lending::default();
        assert_eq!(
            lending.turn(said(None, &[]), Some(OWN), now),
            Turn::Offer(1)
        );
        lending.offered(0);
        assert_eq!(lending.turn(said(None, &[]), Some(OWN), now), Turn::Memory);
        let mut lending = taken(now);
        let refused = said(Some(false), &[]);
        assert_eq!(lending.turn(refused, Some(OWN), now), Turn::Memory);
        assert_eq!(
            lending.turn(said(Some(false), &[0]), Some(OWN), now),
            Turn::Memory
        );
        // Drawing into one has failed.
        let mut lending = taken(now);
        assert_eq!(
            lending.turn(said(Some(true), &[]), Some(OWN), now),
            into(0, 1)
        );
        lending.give_up();
        assert_eq!(
            lending.turn(said(Some(true), &[]), Some(OWN), now),
            Turn::Memory
        );
    }

    #[test]
    fn another_cockpit_begins_anew() {
        let now = Instant::now();
        let mut lending = taken(now);
        assert_eq!(
            lending.turn(said(Some(true), &[]), Some(OWN), now),
            into(0, 1)
        );
        let next = Sharing {
            cockpit: 2,
            ..said(None, &[])
        };
        assert_eq!(lending.turn(next, Some(OWN), now), Turn::Offer(2));
    }
}

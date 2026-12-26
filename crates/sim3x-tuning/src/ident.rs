//! The names of stations by their Morse code.

#[cfg(test)]
mod tests;

use sim3x_lines::{NavChannel, StationIdent};

/// What is being decoded of a station's Morse code. It takes a unit a while: a name counts
/// only after it was heard for so long.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Decoder(Option<Heard>);

/// A station that is heard.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Heard {
    channel: NavChannel,
    ident: StationIdent,
    for_s: f64,
}

impl Decoder {
    /// `step_s` seconds later the station on a channel sends `sent`, or none is heard. The same
    /// one goes on, and another one begins anew.
    pub fn follow(&mut self, sent: Option<(NavChannel, StationIdent)>, step_s: f64) {
        self.0 = sent.map(|(channel, ident)| Heard {
            channel,
            ident,
            for_s: self
                .time_of(channel, ident)
                .map_or(0.0, |for_s| for_s + step_s),
        });
    }

    /// The name of the station that sends `sent`, once it was heard for `limit_s`.
    pub fn name(&self, sent: (NavChannel, StationIdent), limit_s: f64) -> Option<StationIdent> {
        let (channel, ident) = sent;
        let for_s = self.time_of(channel, ident)?;
        (for_s >= limit_s).then_some(ident)
    }

    fn time_of(&self, channel: NavChannel, ident: StationIdent) -> Option<f64> {
        let heard = self.0?;
        (heard.channel == channel && heard.ident == ident).then_some(heard.for_s)
    }
}

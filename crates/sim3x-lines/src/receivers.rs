//! What the transponder tells the display of its receivers for traffic and weather.

/// What the receivers say of themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReceiverState {
    /// They have failed.
    Failed,
    /// They are on and do not listen.
    Standby,
    /// They work and can give no traffic, as without a position of their own.
    Unavailable,
    /// They work.
    Operating,
}

/// The state of the receivers, and what of the air reaches the display through them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DataLinkState {
    /// What they say of themselves.
    pub state: ReceiverState,
    /// They hear a ground station, which relays the traffic its radar sees and the weather.
    pub uplink: bool,
    /// The ground sends the traffic its radar sees on account of this aircraft. That of other
    /// aircraft may be heard without it.
    pub served_by_radar: bool,
    /// What gets through.
    pub passes: Passes,
}

/// What gets through the receivers. The traffic and the weather themselves are not copied
/// here. Traffic that gets through may still be no aircraft at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Passes {
    /// Traffic that is heard on 978 MHz.
    pub traffic_978: bool,
    /// Traffic that is heard on 1090 MHz.
    pub traffic_1090: bool,
    /// Of the traffic that gets through, also that on the ground, as near an airport.
    pub ground_traffic: bool,
    /// New weather.
    pub weather: bool,
    /// Where the ground stations are that are heard, and how strong.
    pub stations: bool,
}

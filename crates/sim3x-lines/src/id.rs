//! The names of the units.

#[cfg(test)]
mod tests;

/// A unit beside the display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitId {
    /// The navigator, with the first radio in it.
    Navigator,
    /// The second radio for speech and navigation.
    SecondRadio,
    /// The transponder, with the receivers of traffic and weather.
    Transponder,
    /// The audio panel.
    AudioPanel,
    /// The standby instrument.
    Standby,
}

impl UnitId {
    /// Every unit there is a name for.
    pub const ALL: [Self; 5] = [
        Self::Navigator,
        Self::SecondRadio,
        Self::Transponder,
        Self::AudioPanel,
        Self::Standby,
    ];

    /// Its id in the names of files, supplies, screens and recorded values. These are stored,
    /// so an id never changes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Navigator => "navigator",
            Self::SecondRadio => "second_radio",
            Self::Transponder => "transponder",
            Self::AudioPanel => "audio_panel",
            Self::Standby => "standby",
        }
    }

    /// The unit with this id, letter for letter.
    pub fn named(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| unit.as_str() == id)
    }
}

//! The groups of settings a pilot replaces.

use serde::{Deserialize, Serialize};

use crate::suite::settings::{
    AlarmSetup, DataBarSetup, DisplaySetup, EngineSetup, HazardSetup, InfoFields, MapSetup,
    NearestSetup, PfdSetup, PositionSetup, SoundSetup, TimeSetup, TrackSetup, Units,
};

/// Replaces a group of settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Setting {
    /// Units.
    Units(Units),
    /// The flight display.
    Pfd(PfdSetup),
    /// The displays.
    Display(DisplaySetup),
    /// Sounds.
    Sound(SoundSetup),
    /// The clock.
    Time(TimeSetup),
    /// How positions are written.
    Position(PositionSetup),
    /// The alarms.
    Alarms(AlarmSetup),
    /// The engine monitor.
    Engine(EngineSetup),
    /// The bar along the top.
    DataBar(DataBarSetup),
    /// The map.
    Map(MapSetup),
    /// Terrain and traffic alerts.
    Hazards(HazardSetup),
    /// The fields of the information page.
    Info(InfoFields),
    /// The track log and the track vector.
    Track(TrackSetup),
    /// The nearest airports.
    Nearest(NearestSetup),
}

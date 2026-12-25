//! The products of the weather, as the pages offer them.

use sim3x_avionics::sensed::WeatherProduct;
use sim3x_avionics::suite::settings::{Shown, WeatherOnMap};

use super::super::super::View;
use super::choice::{self, RadarChoice};

/// A product the pages show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Product {
    Radar,
    CloudTops,
    Winds,
    Temperatures,
    Lightning,
    Metars,
    Airmets,
    CentreAdvisories,
    Sigmets,
    Restrictions,
    PilotReports,
    Turbulence,
    Icing,
}

impl Product {
    /// All of them, as the column of the weather page has them.
    pub(crate) const ALL: [Self; 13] = [
        Self::Radar,
        Self::CloudTops,
        Self::Winds,
        Self::Temperatures,
        Self::Lightning,
        Self::Metars,
        Self::Airmets,
        Self::CentreAdvisories,
        Self::Sigmets,
        Self::Restrictions,
        Self::PilotReports,
        Self::Turbulence,
        Self::Icing,
    ];

    /// Its name on the button of the column.
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Radar => "NEXRAD\nRadar",
            Self::CloudTops => "Cloud Tops\nForecast",
            Self::Winds => "Winds\nAloft",
            Self::Temperatures => "Temps\nAloft",
            Self::Lightning => "Lightning",
            Self::Metars => "METAR",
            Self::Airmets => "G-AIRMET",
            Self::CentreAdvisories => "Center WX\nAdvisory",
            Self::Sigmets => "SIGMET",
            Self::Restrictions => "TFR",
            Self::PilotReports => "Pilot\nReports",
            Self::Turbulence => "Turbulence\nForecast",
            Self::Icing => "Icing\nForecast",
        }
    }

    /// Its name beside its age.
    pub(super) const fn short(self) -> &'static str {
        match self {
            Self::Radar => "Radar",
            Self::CloudTops => "Cloud Tops",
            Self::Winds => "Winds",
            Self::Temperatures => "Temps",
            Self::CentreAdvisories => "CWA",
            Self::PilotReports => "PIREP",
            Self::Turbulence => "Turbulence",
            Self::Icing => "Icing",
            Self::Lightning | Self::Metars | Self::Airmets | Self::Sigmets | Self::Restrictions => {
                self.label()
            }
        }
    }

    /// The product of the broadcast whose age it has. With both radar pictures shown, that is
    /// the regional one's.
    pub(super) fn sent_as(self, view: &View<'_>) -> WeatherProduct {
        match self {
            Self::Radar if choice::radar(view) == RadarChoice::National => {
                WeatherProduct::NationalRadar
            }
            Self::Radar => WeatherProduct::RegionalRadar,
            Self::CloudTops => WeatherProduct::CloudTops,
            Self::Winds | Self::Temperatures => WeatherProduct::Aloft,
            Self::Lightning => WeatherProduct::Lightning,
            Self::Metars => WeatherProduct::Metar,
            Self::Airmets => WeatherProduct::Airmet,
            Self::CentreAdvisories => WeatherProduct::CentreAdvisory,
            Self::Sigmets => WeatherProduct::Sigmet,
            Self::Restrictions => WeatherProduct::FlightRestriction,
            Self::PilotReports => WeatherProduct::PilotReport,
            Self::Turbulence => WeatherProduct::Turbulence,
            Self::Icing => WeatherProduct::Icing,
        }
    }

    /// It is an area with a warning for a part of the country, which a pilot can remove from
    /// a crowded map.
    pub(super) const fn is_warning(self) -> bool {
        matches!(self, Self::Airmets | Self::CentreAdvisories | Self::Sigmets)
    }

    /// The map page shows it at a range, as `setup` has it.
    pub(super) fn is_on_map(self, setup: &WeatherOnMap, range_nm: f64) -> bool {
        /// Clouds are of interest when a large part of the country is in sight.
        const CLOUDS_FROM_NM: f64 = 30.0;
        match self {
            Self::Radar => setup.radar.at(range_nm, 120.0),
            // This one is shown from the range it is set to on.
            Self::CloudTops => match setup.cloud_tops {
                Shown::Off => false,
                Shown::On => true,
                Shown::Auto => range_nm >= CLOUDS_FROM_NM,
                Shown::UpTo(from_nm) => range_nm >= f64::from(from_nm),
            },
            Self::Lightning => setup.lightning.at(range_nm, 30.0),
            Self::Metars => setup.metars.at(range_nm, 20.0),
            Self::Airmets => setup.airmets.at(range_nm, 80.0),
            Self::CentreAdvisories => setup.centre_advisories.at(range_nm, 80.0),
            Self::Sigmets => setup.sigmets.at(range_nm, 120.0),
            Self::Restrictions => setup.restrictions.at(range_nm, 30.0),
            Self::PilotReports => setup.pilot_reports.at(range_nm, 30.0),
            Self::Winds | Self::Temperatures | Self::Turbulence | Self::Icing => false,
        }
    }
}

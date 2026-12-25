//! The receiver of the data link: the weather the ground stations broadcast, that they see
//! in the simulated air, and the traffic.
//!
//! Every product comes when it is due, a piece at a time, so that observing the weather
//! never holds the simulation up. The advisories and the forecasts are drawn from what the
//! air is like, as a forecaster would. What the air cannot tell, the notices, the flight
//! restrictions and which pilots report, is a scenario that is the same every time.

mod advisory;
mod aloft;
mod chance;
mod ground;
mod lightning;
mod notices;
mod pilots;
mod report;
mod scan;
mod survey;
mod traffic;

pub(crate) use ground::Ground;
pub(crate) use traffic::{receiver, transponding};

use sim_atmosphere::AtmosphereField;
use sim_geo::UtcTime;
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{NavDb, NavPoint};
use sim3x_avionics::sensed::{
    Advisory, Metar, Notam, Observed, Weather, WeatherProduct, WeatherSlice,
};

use aloft::Sounding;
use lightning::Strikes;
use pilots::Pilots;
use report::{Forecasts, Reports};
use scan::Scan;
use survey::Survey;

/// What the stations broadcast, that which matters most first.
const BROADCAST: [WeatherProduct; 15] = [
    WeatherProduct::RegionalRadar,
    WeatherProduct::FlightRestriction,
    WeatherProduct::Metar,
    WeatherProduct::Lightning,
    WeatherProduct::Sigmet,
    WeatherProduct::CentreAdvisory,
    WeatherProduct::Airmet,
    WeatherProduct::Taf,
    WeatherProduct::Notam,
    WeatherProduct::PilotReport,
    WeatherProduct::NationalRadar,
    WeatherProduct::Aloft,
    WeatherProduct::CloudTops,
    WeatherProduct::Icing,
    WeatherProduct::Turbulence,
];

/// The receiver: what it holds, and the product coming in.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct DataLink {
    held: Weather,
    now_utc_s: Option<f64>,
    /// When each product of [`BROADCAST`] was last sent.
    sent_utc_s: [Option<f64>; BROADCAST.len()],
    incoming: Option<Incoming>,
}

/// A product partly received.
#[derive(Debug, Clone, PartialEq)]
enum Incoming {
    Radar(WeatherProduct, Scan),
    CloudTops(Scan),
    Reports(Reports),
    Forecasts(Forecasts),
    Aloft(Sounding),
    Lightning(Strikes),
    PilotReports(Pilots),
    /// What is worked out of a survey of the air, and that.
    Forecast(WeatherProduct, Survey, Worked),
    /// What comes in one piece.
    Notices(LatLon, Vec<Notam>),
    Restrictions(LatLon, Vec<Advisory>),
}

/// What a forecaster makes of a survey of the air.
#[derive(Debug, Clone, PartialEq)]
enum Worked {
    /// Nothing yet.
    Nothing,
    Slices(Vec<WeatherSlice>),
    Advisories(Vec<Advisory>),
}

/// The air as the stations find it.
#[derive(Clone, Copy)]
struct Air<'a> {
    field: &'a dyn AtmosphereField,
    utc: UtcTime,
    db: &'a dyn NavDb,
}

/// What the station of `airport` observes of `field` at `utc`; nothing where the air is not
/// known.
pub(crate) fn observed(
    airport: &NavPoint,
    field: &dyn AtmosphereField,
    utc: UtcTime,
    db: &dyn NavDb,
) -> Option<Metar> {
    let (report, _) = report::observe(airport, Air { field, utc, db })?;
    Some(report)
}

impl DataLink {
    /// Receives the next piece of the broadcast at `at`, when a station is in reach that
    /// observes the `field`, and gives what the receiver holds at `utc_s`: nothing until it
    /// has heard a station.
    pub(crate) fn listen(
        &mut self,
        at: LatLon,
        utc_s: f64,
        field: Option<&dyn AtmosphereField>,
        db: &dyn NavDb,
    ) -> Option<Weather> {
        let since_s = self.now_utc_s.map_or(0.0, |then| utc_s - then);
        if since_s < 0.0 {
            // What was observed later than now is not known now.
            *self = Self::default();
        }
        self.now_utc_s = Some(utc_s);
        self.held.grow_older(since_s.max(0.0) / 60.0);
        let Some(field) = field else {
            self.lose_the_station();
            return self.has_heard().then(|| self.held.clone());
        };
        let air = Air {
            field,
            utc: UtcTime::from_unix_seconds(utc_s),
            db,
        };
        if self.incoming.is_none() {
            self.incoming = self.next_due(utc_s).map(|due| Incoming::tune(due, at, db));
        }
        if let Some(incoming) = &mut self.incoming
            && incoming.receive(air)
            && let Some(whole) = self.incoming.take()
        {
            whole.keep(&mut self.held);
        }
        Some(self.held.clone())
    }

    /// What was coming in is lost, and has to be sent again.
    fn lose_the_station(&mut self) {
        let Some(incoming) = self.incoming.take() else {
            return;
        };
        let lost = BROADCAST.iter().zip(&mut self.sent_utc_s);
        for (_, sent) in lost.filter(|(product, _)| **product == incoming.product()) {
            *sent = None;
        }
    }

    /// Whether it has heard a station, now or before.
    fn has_heard(&self) -> bool {
        self.sent_utc_s.iter().any(Option::is_some)
    }

    /// The next product that is due to be sent.
    fn next_due(&mut self, utc_s: f64) -> Option<WeatherProduct> {
        let every = BROADCAST.into_iter().zip(&mut self.sent_utc_s);
        let mut due = every.filter(|(product, sent)| {
            sent.is_none_or(|sent| utc_s - sent >= product.sent_every_min() * 60.0)
        });
        let (product, sent) = due.next()?;
        *sent = Some(utc_s);
        Some(product)
    }
}

impl Incoming {
    fn tune(product: WeatherProduct, at: LatLon, db: &dyn NavDb) -> Self {
        match product {
            WeatherProduct::RegionalRadar => Self::Radar(product, Scan::regional_radar(at)),
            WeatherProduct::NationalRadar => Self::Radar(product, Scan::national_radar(at)),
            WeatherProduct::CloudTops => Self::CloudTops(Scan::cloud_tops(at)),
            WeatherProduct::Metar => Self::Reports(Reports::of(report::stations(at, db))),
            WeatherProduct::Taf => Self::Forecasts(Forecasts::of(report::stations(at, db))),
            WeatherProduct::Aloft => Self::Aloft(Sounding::around(at)),
            WeatherProduct::Lightning => Self::Lightning(Strikes::around(at)),
            WeatherProduct::PilotReport => {
                Self::PilotReports(Pilots::near(report::stations(at, db)))
            }
            WeatherProduct::Notam => Self::Notices(at, Vec::new()),
            WeatherProduct::FlightRestriction => Self::Restrictions(at, Vec::new()),
            WeatherProduct::Turbulence
            | WeatherProduct::Icing
            | WeatherProduct::Airmet
            | WeatherProduct::Sigmet
            | WeatherProduct::CentreAdvisory => {
                Self::Forecast(product, Survey::around(at), Worked::Nothing)
            }
        }
    }

    const fn product(&self) -> WeatherProduct {
        match self {
            Self::Radar(product, _) | Self::Forecast(product, ..) => *product,
            Self::CloudTops(_) => WeatherProduct::CloudTops,
            Self::Reports(_) => WeatherProduct::Metar,
            Self::Forecasts(_) => WeatherProduct::Taf,
            Self::Aloft(_) => WeatherProduct::Aloft,
            Self::Lightning(_) => WeatherProduct::Lightning,
            Self::PilotReports(_) => WeatherProduct::PilotReport,
            Self::Notices(..) => WeatherProduct::Notam,
            Self::Restrictions(..) => WeatherProduct::FlightRestriction,
        }
    }

    /// Receives one piece, and says whether it was the last.
    fn receive(&mut self, air: Air<'_>) -> bool {
        match self {
            Self::Radar(_, scan) | Self::CloudTops(scan) => scan.receive(air),
            Self::Reports(reports) => reports.receive(air),
            Self::Forecasts(forecasts) => forecasts.receive(air),
            Self::Aloft(sounding) => sounding.receive(air),
            Self::Lightning(strikes) => strikes.receive(air),
            Self::PilotReports(pilots) => pilots.receive(air),
            Self::Notices(at, of) => {
                *of = notices::notices(&notices::airports(*at, air), air);
                true
            }
            Self::Restrictions(at, of) => {
                *of = notices::restrictions(&notices::airports(*at, air), air);
                true
            }
            Self::Forecast(product, survey, worked) => {
                let whole = survey.receive(air);
                if whole {
                    *worked = Worked::out(*product, survey, air);
                }
                whole
            }
        }
    }

    /// Puts it in the place of what was held of the product.
    fn keep(self, held: &mut Weather) {
        let product = self.product();
        match self {
            Self::Radar(WeatherProduct::NationalRadar, scan) => {
                held.national.receive(scan.picture);
            }
            Self::Radar(_, scan) => held.regional.receive(scan.picture),
            Self::CloudTops(scan) => held.cloud_tops = Some(scan.picture),
            Self::Reports(reports) => held.metars = reports.of,
            Self::Forecasts(forecasts) => held.forecasts = forecasts.of,
            Self::Aloft(sounding) => held.aloft = now(sounding.of),
            Self::Lightning(strikes) => held.lightning = now(strikes.of),
            Self::PilotReports(pilots) => held.pilot_reports = pilots.of,
            Self::Notices(_, of) => held.notams = of,
            Self::Forecast(_, _, Worked::Slices(slices)) => {
                let forecast = now(slices);
                if product == WeatherProduct::Icing {
                    held.icing = forecast;
                } else {
                    held.turbulence = forecast;
                }
            }
            Self::Restrictions(_, of) | Self::Forecast(_, _, Worked::Advisories(of)) => {
                held.advisories.retain(|a| a.kind.product() != product);
                held.advisories.extend(of);
            }
            Self::Forecast(_, _, Worked::Nothing) => {}
        }
    }
}

/// What was observed just now.
const fn now<T>(of: Vec<T>) -> Observed<T> {
    Observed { of, age_min: 0.0 }
}

impl Worked {
    fn out(product: WeatherProduct, survey: &Survey, air: Air<'_>) -> Self {
        match product {
            WeatherProduct::Turbulence => Self::Slices(survey.slices(|level| level.turbulence)),
            WeatherProduct::Icing => {
                let mut slices = survey.slices(|level| level.icing);
                for (place, slice) in slices.iter_mut().enumerate() {
                    slice.large_drops = survey.large_drops(place);
                }
                Self::Slices(slices)
            }
            _ => Self::Advisories(advisory::drawn(product, survey, air)),
        }
    }
}

//! What the receiver of the data link says of itself and of the products it holds.

use sim3x_avionics::sensed::WeatherProduct;

use super::super::super::View;
use super::super::super::act::{Act, HazardWindow, Popup};
use super::super::super::forms::Row;
use super::super::super::position;
use super::sky::written;

/// The products held and their ages.
pub(crate) fn products(view: &View<'_>) -> Vec<Row> {
    let weather = view.suite.sensed.weather.as_ref();
    let age = |product| written(weather.and_then(|weather| weather.age_min(product)));
    let rows = WeatherProduct::ALL.map(|p| Row::Fact(p.name().to_owned(), age(p)));
    let source = Row::Fact("Weather Data Source".to_owned(), "FIS-B".to_owned());
    std::iter::once(source).chain(rows).collect()
}

/// The menu of the page of the data link.
pub(crate) fn data_link_menu() -> Vec<Row> {
    let stations = Popup::Hazard(HazardWindow::Stations);
    vec![Row::Button(
        "Ground Stations".to_owned(),
        Act::Instead(stations),
    )]
}

/// The ground stations heard: how far they are, where, and how strong.
pub(crate) fn stations(view: &View<'_>) -> Vec<Row> {
    let here = view.suite.sensed.gps.map(|fix| fix.at);
    let mut heard: Vec<_> = view.suite.sensed.data_link.stations.iter().collect();
    heard.sort_by(|a, b| b.signal.total_cmp(&a.signal));
    let row = |station: &&sim3x_avionics::sensed::GroundStation| {
        let [north, east] = position::written(station.at, view.suite.settings.position);
        let away = here.map(|here| format!("{:.0} NM   ", here.distance_nm(station.at)));
        let signal = format!("{:.0}%", station.signal * 100.0);
        Row::Fact(
            format!("{north} {east}"),
            format!("{}{signal}", away.unwrap_or_default()),
        )
    };
    heard.iter().map(row).collect()
}

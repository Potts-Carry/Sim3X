//! How much of the bar a field needs with its letters at their full height.

use sim_glass::{PageCaps, Theme, Ui};

use sim3x_avionics::suite::settings::{DataField, FlightField, FuelField, PlaceField, PlanField};

use super::super::act::Act;
use super::super::forms;
use super::super::style::bold;

/// Width of the button that stands in the place of a field: its name is longer than any of
/// theirs.
const EMERGENCY_W: f32 = 74.0;
/// What stays free beside the longer of a field's name and value.
const APART: f32 = 6.0;

/// The widest value a field usually has. The boxes of the bar are placed by it, so that they
/// stay where they are while the value changes.
const fn widest(field: DataField) -> (&'static str, &'static str) {
    const TURN: (&str, &str) = ("000", "°M");
    const TIME: (&str, &str) = ("00:00", "");
    const HEIGHT: (&str, &str) = ("00000", "FT");
    const FUEL: (&str, &str) = ("00.0", "GAL");
    const DEGREES: (&str, &str) = ("-00", "°C");
    match field {
        DataField::Plan(plan) => match plan {
            PlanField::Bearing | PlanField::DesiredTrack | PlanField::CourseToSteer => TURN,
            PlanField::Distance | PlanField::DistanceToDestination => ("00.0", "NM"),
            PlanField::RequiredVerticalSpeed => ("-0000", "FPM"),
            PlanField::RouteSafeAltitude => HEIGHT,
            PlanField::Waypoint => ("VPBRG", ""),
            PlanField::CrossTrack => ("0.00", "NM R"),
            PlanField::ArrivalTime
            | PlanField::ArrivalAtDestination
            | PlanField::TimeEnroute
            | PlanField::TimeToDestination
            | PlanField::TimeToProfile => TIME,
        },
        DataField::Flight(flight) => match flight {
            FlightField::Track => TURN,
            FlightField::AboveGround
            | FlightField::CabinAltitude
            | FlightField::DensityAltitude
            | FlightField::GpsAltitude => HEIGHT,
            FlightField::CarbonMonoxide => ("000", ""),
            FlightField::ClimbPercent => ("-00.0", "%"),
            FlightField::ClimbPerMile => ("-000", "FT/NM"),
            FlightField::FlightLevel => ("FL000", ""),
            FlightField::Load => ("+0.0", "G"),
            FlightField::GlideRatio => ("000.0", ":1"),
            FlightField::GroundSpeed => ("000", "KT"),
            FlightField::Mach => ("0.00", "M"),
            FlightField::StandardDeviation
            | FlightField::AirTemperature
            | FlightField::RamTemperature => DEGREES,
            FlightField::VerticalSpeed => ("-0000", "FPM"),
        },
        DataField::Fuel(fuel) => match fuel {
            FuelField::Economy => ("00.0", "NM/G"),
            FuelField::Flow => ("00.0", "GPH"),
            FuelField::OverDestination | FuelField::Remaining | FuelField::Used => FUEL,
            FuelField::Endurance | FuelField::FlightTime | FuelField::TankTimer => TIME,
        },
        DataField::Place(place) => match place {
            PlaceField::SafeAltitude | PlaceField::Accuracy => HEIGHT,
            PlaceField::ReportedAltimeter => ("00.00", "IN"),
            PlaceField::ReportedWind => ("000°/00", "KT"),
            PlaceField::ReportedHumidity => ("000", "%"),
            PlaceField::ReportedDewPoint | PlaceField::ReportedTemperature => DEGREES,
            PlaceField::Local
            | PlaceField::Universal
            | PlaceField::Sunrise
            | PlaceField::Sunset => TIME,
        },
        DataField::Emergency => ("", ""),
    }
}

/// The least width `field` stands in.
pub(super) fn needed(ui: &mut Ui<'_, '_, Act>, field: DataField) -> f32 {
    if field == DataField::Emergency {
        return EMERGENCY_W;
    }
    let name = bold(PageCaps::LABEL, Theme::WHITE);
    let name = ui.canvas.width(name, field.label());
    let value = bold(PageCaps::VALUE, Theme::WHITE);
    let value = forms::measured_width(ui, value, widest(field));
    name.max(value) + APART
}

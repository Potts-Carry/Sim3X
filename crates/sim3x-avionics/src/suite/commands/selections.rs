//! What the pilots select.

use libm::round;

use crate::command::Select;
use crate::earth::wrap_360;
use crate::navdata::NavDb;
use crate::refusal::Refusal;
use crate::sensed::NavGuidance;
use crate::suite::Suite;
use crate::suite::beside::Beside;
use crate::suite::flight::altimeter_for;
use crate::suite::nav::NavSource;

use super::number;

impl Suite {
    pub(in crate::suite) fn select(
        &mut self,
        select: Select,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        let measured = Refusal::NothingMeasured;
        let selections = &mut self.selections;
        match select {
            Select::Heading(deg) => selections.set_heading(number(deg)?),
            Select::TurnHeading(clicks) => selections.turn_heading(clicks),
            Select::HeadingToCurrent => {
                let heading = self.sensed.attitude.and_then(|a| a.heading_deg);
                selections.set_heading(round(heading.ok_or(measured)?));
            }
            Select::Altitude(ft) => selections.set_altitude(number(ft)?),
            Select::TurnAltitude(clicks) => {
                selections.turn_altitude(clicks, self.flight.altitude_ft)
            }
            Select::AltitudeToCurrent => {
                let altitude = self.flight.altitude_ft.ok_or(measured)?;
                selections.set_altitude(round(altitude / 10.0) * 10.0);
            }
            Select::Baro(inhg) => selections.set_baro(number(inhg)?),
            Select::TurnBaro(clicks) => selections.turn_baro(clicks),
            Select::BaroForField => {
                let field = self.nearest_airport.as_ref().and_then(|a| a.elevation_ft);
                let (field, air) = field.zip(self.sensed.air).ok_or(measured)?;
                let inhg = altimeter_for(air.pressure_alt_ft, field);
                selections.set_baro(round(inhg * 100.0) / 100.0);
            }
            Select::Course(deg) => match self.nav.source {
                NavSource::Vloc(receiver) => {
                    selections.set_course(usize::from(receiver), number(deg)?);
                }
                // Setting a course through a point ends the sequence of the plan, which
                // the pilot asks for by itself.
                NavSource::Gps => {
                    let deg = number(deg)?;
                    let here = self.here();
                    return self.fms.turn_held_course(|_| deg, here, db, beside);
                }
            },
            Select::TurnCourse(clicks) => return self.turn_course(clicks, db, beside),
            Select::CentreCourse => return self.centre_course(),
            Select::Minimums(ft) => {
                selections.minimums_ft = ft.map(number).transpose()?;
            }
            Select::ResetG => self.flight.reset_g(),
            Select::GpsSteering(_) if self.aircraft.has_own_autopilot() => {
                return Err(Refusal::NotInstalled);
            }
            Select::GpsSteering(on) => selections.gps_steering = on,
        }
        Ok(())
    }

    fn turn_course(
        &mut self,
        clicks: i32,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        let turned = |deg: f64| round(deg) + f64::from(clicks);
        match self.nav.source {
            NavSource::Vloc(receiver) => {
                let receiver = usize::from(receiver);
                let now = self.selections.course_deg.get(receiver).copied();
                let now = now.ok_or(Refusal::NoSuchRadio)?;
                self.selections.set_course(receiver, turned(now));
            }
            // The course of a leg is the plan's until the pilot holds one through its end.
            NavSource::Gps => {
                let here = self.here();
                return self.fms.turn_held_course(turned, here, db, beside);
            }
        }
        Ok(())
    }

    /// The course to the station from where the aircraft is.
    fn centre_course(&mut self) -> Result<(), Refusal> {
        let NavSource::Vloc(receiver) = self.nav.source else {
            return Err(Refusal::NoReference);
        };
        let receiver = usize::from(receiver);
        let signal = self.sensed.nav.get(receiver).and_then(Option::as_ref);
        let Some(NavGuidance::Vor { radial_deg }) = signal.map(|signal| signal.guidance) else {
            return Err(Refusal::NothingMeasured);
        };
        let course = round(wrap_360(radial_deg + 180.0));
        self.selections.set_course(receiver, course);
        Ok(())
    }
}

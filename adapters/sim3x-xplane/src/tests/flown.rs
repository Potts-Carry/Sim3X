//! The servos at the controls of a simple aircraft.

use sim3x_avionics::sensed::Yoke;
use sim3x_avionics::suite::afcs::{Commands, ServoCommands};

use super::Datarefs;
use crate::{Controls, Sensing, Servos};

mod pushed;

const DT_S: f64 = 0.04;
const ROLL: &str = "sim/joystick/servo_roll_ratio";
const PITCH: &str = "sim/joystick/servo_pitch_ratio";
const TRIM: &str = "sim/cockpit2/controls/elevator_trim";
const OVERRIDE: &str = "sim/operation/override/override_autopilot";

/// An aircraft whose controls are the sum of the pilot's yoke and the servos, as in X-Plane.
struct Aircraft {
    datarefs: Datarefs,
    servos: Servos,
    sensing: Sensing,
    /// Bank and pitch, degrees, and their rates.
    is: [f64; 2],
    rates: [f64; 2],
    /// The pilot's own hand.
    yoke: [f64; 2],
    held: Yoke,
    asked: ServoCommands,
    /// Datagrams that were sent.
    sent: usize,
}

impl Aircraft {
    /// The pilot holds the nose with the elevator, out of trim.
    fn new() -> Self {
        let mut datarefs = Datarefs::flying();
        datarefs.set(TRIM, 0.0);
        Self {
            datarefs,
            servos: Servos::default(),
            sensing: Sensing::default(),
            is: [0.0, 2.0],
            rates: [0.0, 0.0],
            yoke: [0.05, 0.2],
            held: Yoke::default(),
            asked: ServoCommands::default(),
            sent: 0,
        }
    }

    fn follow(&mut self, roll_deg: f64, pitch_deg: f64) {
        self.asked.follow = Some(Commands {
            roll_deg,
            pitch_deg,
        });
    }

    fn fly(&mut self, seconds: f64) {
        for _ in 0..(seconds / DT_S) as usize {
            for (path, value) in [
                (
                    "sim/cockpit2/gauges/indicators/roll_AHARS_deg_pilot",
                    self.is[0],
                ),
                (
                    "sim/cockpit2/gauges/indicators/pitch_AHARS_deg_pilot",
                    self.is[1],
                ),
            ] {
                self.datarefs.set(path, value as f32);
            }
            let record = self.datarefs.record();
            let report = self.servos.report(self.held);
            let sensed = self.sensing.sense(&record, report, 1.0, DT_S);
            let at = (&sensed, &record);
            if let Some(moved) = self.servos.drive(&self.asked, self.held, at, DT_S) {
                self.take(&moved.datagrams());
            }
            self.respond();
        }
    }

    fn take(&mut self, datagrams: &[Vec<u8>]) {
        for datagram in datagrams {
            self.datarefs.take(datagram);
        }
        self.sent = self.sent.wrapping_add(datagrams.len());
    }

    /// What the servos add, which is nothing without the override.
    fn servo(&self) -> [f64; 2] {
        let on = f64::from(self.datarefs.get(OVERRIDE));
        [ROLL, PITCH].map(|path| f64::from(self.datarefs.get(path)) * on)
    }

    fn respond(&mut self) {
        let [aileron, elevator] = self.servo();
        let trim = f64::from(self.datarefs.get(TRIM));
        let roll = 60.0 * (aileron + self.yoke[0] - 0.05);
        let nose_up = elevator + self.yoke[1] + 1.5 * trim - 0.2;
        let pitch = 30.0 * nose_up - 0.4 * (self.is[1] - 2.0);
        for ((is, rate), (to, lag_s)) in self
            .is
            .iter_mut()
            .zip(&mut self.rates)
            .zip([(roll, 0.15), (pitch, 0.3)])
        {
            *rate += (to - *rate) * DT_S / lag_s;
            *is += *rate * DT_S;
        }
    }
}

#[test]
fn the_servos_fly_the_attitude_and_trim_the_elevator_free() {
    let mut aircraft = Aircraft::new();
    aircraft.follow(20.0, 5.0);
    aircraft.fly(1.0);
    // The pilot lets go of the yoke, and the servo has to hold what he did.
    aircraft.yoke = [0.05, 0.0];
    aircraft.fly(40.0);
    let [roll, pitch] = aircraft.is;
    assert!((roll - 20.0).abs() < 0.3, "bank {roll}");
    assert!((pitch - 5.0).abs() < 0.3, "pitch {pitch}");
    let [_, elevator] = aircraft.servo();
    assert!(elevator.abs() < 0.07, "still holds {elevator}");
    assert!(aircraft.datarefs.get(TRIM) > 0.01, "nose up is positive");
}

#[test]
fn engaging_adds_nothing_to_the_yoke_at_first() {
    let mut aircraft = Aircraft::new();
    aircraft.fly(1.0);
    assert_eq!(aircraft.sent, 0, "nothing is sent while nobody asks");
    // What the servos held when they were on last is not taken up again.
    aircraft.datarefs.set(ROLL, 0.5);
    let [roll, pitch] = aircraft.is;
    aircraft.follow(roll, pitch);
    aircraft.fly(DT_S);
    let [aileron, elevator] = aircraft.servo();
    assert!(
        aileron.abs() < 0.02 && elevator.abs() < 0.02,
        "{aileron} {elevator}"
    );
    assert_eq!(aircraft.datarefs.get(OVERRIDE), 1.0);
}

#[test]
fn released_the_controls_are_the_pilots_alone() {
    let mut aircraft = Aircraft::new();
    aircraft.follow(20.0, 5.0);
    aircraft.fly(0.4);
    assert_ne!(aircraft.servo(), [0.0, 0.0]);
    let trim = aircraft.datarefs.get(TRIM);
    aircraft.take(&Controls::release());
    for path in [ROLL, PITCH, OVERRIDE] {
        assert_eq!(aircraft.datarefs.get(path), 0.0, "{path}");
    }
    assert_eq!(aircraft.datarefs.get(TRIM), trim, "the trim stays");
}

#[test]
fn the_trim_switch_works_with_the_autopilot_off() {
    let mut aircraft = Aircraft::new();
    aircraft.held.trim = 1;
    aircraft.fly(1.0);
    let trim = aircraft.datarefs.get(TRIM);
    assert!(
        (trim - 0.06).abs() < 0.003,
        "nose up at the switch's speed: {trim}"
    );
    assert_eq!(aircraft.datarefs.get(OVERRIDE), 0.0);
}

#[test]
fn the_trim_wheel_is_the_pilots_while_its_motor_rests() {
    let mut aircraft = Aircraft::new();
    aircraft.follow(0.0, 2.0);
    aircraft.fly(5.0);
    aircraft.datarefs.set(TRIM, 0.01);
    aircraft.fly(0.2);
    assert_eq!(aircraft.datarefs.get(TRIM), 0.01);
}

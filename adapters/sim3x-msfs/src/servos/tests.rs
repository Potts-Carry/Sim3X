//! The pitch servo against the nose of the simulator's own Cessna, as it was measured in
//! version 1.9.37 with small steps of the elevator and of the trim and no autopilot.
//!
//! The numbers are the fits to the two larger steps. Those to the two smaller ones came out at
//! 60 and 5,500 for the elevator, so the tests ask for room on both sides.

use std::collections::VecDeque;

use sim3x_avionics::sensed::{Attitude, Sensed, Yoke};
use sim3x_avionics::suite::afcs::{Commands, ServoCommands};
use sim3x_servos::{Controls, Gains, Servos as Law};

use super::GAINS;

/// The simulator sends so many frames each second.
const FRAMES: f64 = 30.0;
/// What a degree of trim does, as a share of the elevator.
const TRIM_WORKS: f64 = 0.041;
const TRIM_DEG: f64 = 22.0;

/// How the nose answers at one airspeed.
#[derive(Debug, Clone, Copy)]
struct Nose {
    ias_kt: f64,
    /// Degrees per second, each second, for all of the elevator.
    elevator: f64,
    /// What slows the pitching down, for each degree per second.
    damping: f64,
    /// What turns the nose back into the wind, for each degree off it.
    stiffness: f64,
    /// How fast the flight path follows, per second.
    lift: f64,
    /// Until the elevator is felt, seconds.
    late_s: f64,
}

const FAST: Nose = Nose {
    ias_kt: 134.0,
    elevator: 2_628.0,
    damping: 11.2,
    stiffness: 152.0,
    lift: 2.0,
    late_s: 0.069,
};
const SLOW: Nose = Nose {
    ias_kt: 115.0,
    elevator: 1_116.0,
    damping: 3.5,
    stiffness: 104.0,
    lift: 4.0,
    late_s: 0.046,
};

/// How far the nose goes past or stays off what is asked in the end, and how much it still
/// swings then, degrees.
#[derive(Debug, Clone, Copy, Default)]
struct Flown {
    off_deg: f64,
    swing_deg: f64,
}

/// Flies the nose up by 5 degrees, down by 8 and up by 3, each for 12 seconds. The simulator
/// draws no frame for `stutter_s` every three seconds, but its aircraft flies on.
fn fly(gains: Gains, nose: Nose, stutter_s: f64) -> Flown {
    const STEP_S: f64 = 1.0 / 600.0;
    let mut law = Law::new(gains);
    let (mut pitch_deg, mut rate, mut off_wind, mut flown) = (0.0, 0.0, 0.0, Flown::default());
    let mut put = Controls::default();
    let mut on_its_way = VecDeque::from([(0.0, 0.0)]);
    let (mut now_s, mut frame_s, mut next_stutter_s) = (0.0, 0.0, 3.0);
    for asked_deg in [5.0, -3.0, 0.0] {
        let until_s = now_s + 12.0;
        let mut ends = [f64::INFINITY, f64::NEG_INFINITY];
        while now_s < until_s {
            let mut dt_s = 1.0 / FRAMES;
            if now_s >= next_stutter_s {
                dt_s += stutter_s;
                next_stutter_s += 3.0;
            }
            let attitude = Attitude {
                pitch_deg,
                ..Attitude::default()
            };
            let sensed = Sensed {
                attitude: Some(attitude),
                air: Some(sim3x_avionics::sensed::AirData {
                    ias_kt: nose.ias_kt,
                    ..Default::default()
                }),
                ..Sensed::default()
            };
            let asked = ServoCommands {
                follow: Some(Commands {
                    roll_deg: 0.0,
                    pitch_deg: asked_deg,
                }),
                ..ServoCommands::default()
            };
            let moved = law.drive(&asked, Yoke::default(), (&sensed, put), frame_s);
            put = moved.unwrap_or(put);
            let works = put.pitch + put.trim * TRIM_DEG * TRIM_WORKS;
            on_its_way.push_back((now_s + 1.0 / FRAMES + nose.late_s, works));
            frame_s = dt_s;
            let next_s = now_s + dt_s;
            while now_s < next_s {
                while on_its_way.get(1).is_some_and(|(at_s, _)| *at_s <= now_s) {
                    on_its_way.pop_front();
                }
                let felt = on_its_way[0].1;
                let turning =
                    nose.elevator * felt - nose.damping * rate - nose.stiffness * off_wind;
                rate += turning * STEP_S;
                off_wind += (rate - nose.lift * off_wind) * STEP_S;
                pitch_deg += rate * STEP_S;
                now_s += STEP_S;
            }
            if now_s > until_s - 5.0 {
                ends = [ends[0].min(pitch_deg), ends[1].max(pitch_deg)];
                flown.off_deg = flown.off_deg.max((pitch_deg - asked_deg).abs());
            }
        }
        flown.swing_deg = flown.swing_deg.max(ends[1] - ends[0]);
    }
    flown
}

#[test]
fn the_nose_settles_with_the_simulators_own_gains() {
    for nose in [FAST, SLOW] {
        for stronger in [0.7, 1.0, 1.5] {
            for stutter_s in [0.0, 0.5] {
                let nose = Nose {
                    elevator: nose.elevator * stronger,
                    ..nose
                };
                let flown = fly(GAINS, nose, stutter_s);
                assert!(
                    flown.off_deg < 2.5 && flown.swing_deg < 2.0,
                    "{nose:?}, stutter {stutter_s} s: {flown:?}"
                );
            }
        }
    }
}

#[test]
fn the_nose_swings_up_with_the_gains_for_other_simulators() {
    for nose in [FAST, SLOW] {
        let flown = fly(Gains::LIGHT_AIRCRAFT, nose, 0.0);
        assert!(flown.swing_deg > 8.0, "{nose:?}: {flown:?}");
    }
}

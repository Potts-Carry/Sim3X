//! The autopilot's servos at FlightGear's controls: the attitude the flight director asks
//! for, flown with the ailerons, the elevator and its trim, and the push of envelope
//! protection.
//!
//! The pilot's hand and a line sent here write to the same ailerons and elevator, and the
//! later one stands. That is right while the autopilot has them. Protection only pushes
//! against the hand, so it works through the trims of both, which the aircraft adds. What it
//! adds is taken back when it ends, and the trims are where the pilot had them.

use sim3x_avionics::sensed::{Sensed, Servos as Report, Yoke};
use sim3x_avionics::suite::afcs::{Push, ServoCommands};

use crate::protocol::{Record, line};

/// The airspeed the gains are for: the controls work with the square of the speed.
const GAINS_AT_KT: f64 = 100.0;
/// The most the servos hold of either control.
const MOST: f64 = 0.6;
/// The trim motor: what the elevator holds on average over this long, seconds, starts it
/// above the first share and stops it below the second. Full travels per second.
const EFFORT_OVER_S: f64 = 1.5;
const TRIM_FROM: f64 = 0.06;
const TRIM_UNTIL: f64 = 0.015;
const TRIM_PER_S: f64 = 0.03;
const SWITCH_PER_S: f64 = 0.06;
/// FlightGear shows the trims as they were some lines ago. This close to where they are sent
/// they are there: the motor moves them less in that time.
const THERE_WITHIN: f64 = 0.005;

/// How a servo turns the aircraft about its axis.
struct Axis {
    /// Turning toward the attitude: rate per degree off it, and the fastest, degrees per
    /// second.
    per_s: f64,
    fastest: f64,
    /// Share of the control's travel for each degree per second off that rate, and for each
    /// degree that adds up to. Negative where the control goes down for more.
    at_once: f64,
    with_time: f64,
}

/// Of the bank and of the pitch.
const AXES: [Axis; 2] = [
    Axis {
        per_s: 1.2,
        fastest: 12.0,
        at_once: 0.02,
        with_time: 0.012,
    },
    Axis {
        per_s: 0.8,
        fastest: 4.0,
        at_once: -0.03,
        with_time: -0.04,
    },
];

/// Where FlightGear's controls are to stand: 1 is the right aileron up, the elevator down
/// and the trims the same.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// The ailerons.
    pub aileron: f64,
    /// The elevator.
    pub elevator: f64,
    /// The aileron trim.
    pub aileron_trim: f64,
    /// The elevator trim.
    pub trim: f64,
}

impl Controls {
    /// The controls as `record` has them.
    #[must_use]
    pub fn of(record: &Record) -> Self {
        let at = |name: &str| {
            let path = format!("/controls/flight/{name}");
            record.number(&path).unwrap_or_default()
        };
        Self {
            aileron: at("aileron"),
            elevator: at("elevator"),
            aileron_trim: at("aileron-trim"),
            trim: at("elevator-trim"),
        }
    }

    const fn trims(&self) -> [f64; 2] {
        [self.aileron_trim, self.trim]
    }

    const fn with_trims(self, [aileron_trim, trim]: [f64; 2]) -> Self {
        Self {
            aileron_trim,
            trim,
            ..self
        }
    }
}

/// What is sent to FlightGear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Moved {
    /// The servos have all controls.
    All(Controls),
    /// The trims only: the pilot has the ailerons and the elevator.
    Trims(Controls),
}

impl Moved {
    /// The line that puts them there. FlightGear leaves alone what a short line does not
    /// reach.
    #[must_use]
    pub fn line(self) -> String {
        match self {
            Self::All(to) => line(&[to.aileron_trim, to.trim, to.aileron, to.elevator]),
            Self::Trims(to) => line(&to.trims()),
        }
    }
}

/// The pitch and roll servos and the pitch trim motor.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Servos {
    /// What the servos hold of the ailerons and the elevator, while they are engaged.
    held: Option<[f64; 2]>,
    /// The bank and the pitch a step ago, while they work.
    before: Option<[f64; 2]>,
    effort: f64,
    trimming: bool,
    push: Option<Pushing>,
}

/// Envelope protection at the trims.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Pushing {
    /// Where the trims stand without it.
    from: [f64; 2],
    /// What it adds to them, and how much of that has added up with time.
    adds: [f64; 2],
    held: [f64; 2],
    /// It is over. The trims are sent back until FlightGear shows them there.
    over: bool,
}

/// The attitude in a step of the servos.
struct Step {
    is: [f64; 2],
    before: [f64; 2],
    /// More of the control is needed where the air is slower.
    share: f64,
    dt_s: f64,
}

impl Step {
    /// Where the controls go that turn the aircraft `to` an attitude, neither beyond its part
    /// of `most`. What adds up with time is kept in `held`.
    fn toward(&self, to: [f64; 2], held: &mut [f64; 2], most: [f64; 2]) -> [f64; 2] {
        let mut at = [0.0; 2];
        let turns = self.is.into_iter().zip(self.before).zip(to);
        let servos = held.iter_mut().zip(&mut at).zip(most);
        for ((axis, ((is, before), to)), ((held, at), most)) in AXES.iter().zip(turns).zip(servos) {
            let wanted = ((to - is) * axis.per_s).clamp(-axis.fastest, axis.fastest);
            let off = wanted - (is - before) / self.dt_s;
            *held = (*held + self.share * axis.with_time * off * self.dt_s).clamp(-most, most);
            *at = (*held + self.share * axis.at_once * off).clamp(-most, most);
        }
        at
    }
}

impl Servos {
    /// Moves the `controls` for `dt_s` as the avionics that read `sensed` ask, or as the
    /// yoke's trim switch does. While neither moves any there is nothing to send, and the
    /// pilot has them. The yoke's disconnect button takes the power from the servos and the
    /// trim motor for as long as it is held, whatever is asked, and the switch is dead while
    /// the autopilot has failed.
    pub fn drive(
        &mut self,
        asked: &ServoCommands,
        yoke: Yoke,
        (sensed, controls): (&Sensed, Controls),
        dt_s: f64,
    ) -> Option<Moved> {
        let mut controls = self.without_push(controls);
        if yoke.disconnect {
            self.rest();
            return self.push.map(|_| Moved::Trims(controls));
        }
        let switch = if asked.trim_dead { 0 } else { yoke.trim };
        let switched = f64::from(switch.signum()) * SWITCH_PER_S * dt_s;
        controls.trim = (controls.trim - switched).clamp(-1.0, 1.0);
        let is = sensed.attitude.filter(|_| dt_s > 0.0);
        let step = is.map(|is| self.step(sensed, [is.roll_deg, is.pitch_deg], dt_s));
        let moved = match (step, asked.follow) {
            (Some(step), Some(to)) => {
                let to = [to.roll_deg, to.pitch_deg];
                Moved::All(self.follow(&step, to, controls))
            }
            (Some(step), None) if asked.push.active() => {
                let asked = [asked.push.roll, asked.push.pitch];
                Moved::Trims(self.push_back(&step, asked, controls))
            }
            _ => {
                self.rest();
                if let Some(push) = &mut self.push {
                    push.from = controls.trims();
                } else if switch == 0 {
                    return None;
                }
                Moved::Trims(controls)
            }
        };
        Some(moved)
    }

    fn step(&self, sensed: &Sensed, is: [f64; 2], dt_s: f64) -> Step {
        let ias_kt = sensed.air.map_or(GAINS_AT_KT, |air| air.ias_kt);
        Step {
            is,
            before: self.before.unwrap_or(is),
            share: (GAINS_AT_KT / ias_kt.max(1.0)).powi(2).clamp(0.4, 2.5),
            dt_s,
        }
    }

    /// Lets go of the controls, as also after a time in which nothing was heard of the
    /// aircraft. What protection has added to the trims is still to be taken back.
    pub fn rest(&mut self) {
        let push = self.push.map(|push| push.ended_at(push.from));
        *self = Self {
            push,
            ..Self::default()
        };
    }

    /// Lets go for good. What is still to be sent for it: the trims without what protection has
    /// added.
    #[must_use]
    pub fn let_go(&mut self) -> Option<Moved> {
        let push = self.push.take();
        *self = Self::default();
        push.map(|push| Moved::Trims(Controls::default().with_trims(push.from)))
    }

    /// The `controls` as they stand without what protection has added.
    fn without_push(&mut self, controls: Controls) -> Controls {
        let Some(push) = self.push else {
            return controls;
        };
        let mut trims = push.from.into_iter().zip(controls.trims());
        if push.over && trims.all(|(from, shown)| (from - shown).abs() < THERE_WITHIN) {
            self.push = None;
            return controls;
        }
        controls.with_trims(push.from)
    }

    /// The controls on the way `to` an attitude.
    fn follow(&mut self, step: &Step, to: [f64; 2], controls: Controls) -> Controls {
        // The servos take them over where the pilot has them, with what protection has added.
        let mut held = self.held.unwrap_or_else(|| {
            let [aileron, elevator] = self.push.map_or([0.0; 2], |push| push.adds);
            [controls.aileron + aileron, controls.elevator + elevator]
        });
        let [aileron, elevator] = step.toward(to, &mut held, [MOST; 2]);
        self.held = Some(held);
        self.before = Some(step.is);
        let trim = self.trim((controls.trim, elevator), step.dt_s);
        let moved = Controls {
            aileron,
            elevator,
            trim,
            ..controls
        };
        self.push = self.push.map(|push| push.ended_at(moved.trims()));
        moved
    }

    /// The controls with the trims pushed as `asked` against the pilot's hand.
    fn push_back(&mut self, step: &Step, asked: [Option<Push>; 2], controls: Controls) -> Controls {
        let mut held = self.push.map_or([0.0; 2], |push| push.held);
        let [roll, pitch] = asked;
        let most = asked.map(|push| push.map_or(0.0, |push| push.share()));
        let [is_roll, is_pitch] = step.is;
        let to = [
            roll.map_or(is_roll, |push| push.toward_deg),
            pitch.map_or(is_pitch, |push| push.toward_deg),
        ];
        let adds = step.toward(to, &mut held, most);
        let from = controls.trims();
        *self = Self {
            before: Some(step.is),
            push: Some(Pushing {
                from,
                adds,
                held,
                over: false,
            }),
            ..Self::default()
        };
        let [[aileron, elevator], [adds_aileron, adds_elevator]] = [from, adds];
        let limited = |trim: f64| trim.clamp(-1.0, 1.0);
        controls.with_trims([
            limited(aileron + adds_aileron),
            limited(elevator + adds_elevator),
        ])
    }

    /// Where the trim is after `dt_s`: the motor runs until the elevator servo holds nothing.
    fn trim(&mut self, (trim, elevator): (f64, f64), dt_s: f64) -> f64 {
        self.effort += (elevator - self.effort) * (dt_s / EFFORT_OVER_S).min(1.0);
        self.trimming = self.effort.abs() > if self.trimming { TRIM_UNTIL } else { TRIM_FROM };
        let run = if self.trimming {
            self.effort.signum() * TRIM_PER_S * dt_s
        } else {
            0.0
        };
        (trim + run).clamp(-1.0, 1.0)
    }

    /// What the servos tell the avionics.
    #[must_use]
    pub fn report(&self, yoke: Yoke) -> Report {
        Report {
            available: true,
            disconnect_held: yoke.disconnect,
            pitch_effort: -self.effort / MOST,
            trim_switch: yoke.trim != 0,
            trim_failed: false,
        }
    }
}

impl Pushing {
    /// Nothing of it is left but the trims, which are to stand at `from`.
    fn ended_at(self, from: [f64; 2]) -> Self {
        Self {
            from,
            over: true,
            ..Self::default()
        }
    }
}

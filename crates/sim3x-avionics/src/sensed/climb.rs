//! The vertical speed, for hosts whose simulator tells only the pressure altitude.

#[cfg(test)]
mod tests;

/// It is that of the pressure altitude, smoothed over this long, seconds.
const OVER_S: f64 = 0.6;
/// A pressure altitude that changes faster than this was put there, feet per second.
const JUMP_FT_S: f64 = 1_000.0;
/// How long it measures before it tells a vertical speed, where no other unit has one, seconds.
const START_S: f64 = 0.5;
const SECONDS_PER_MINUTE: f64 = 60.0;

/// The memory of an air data unit, from which it works out the vertical speed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Climb {
    /// The pressure altitude a frame ago, feet.
    altitude_ft: Option<f64>,
    rate: Rate,
}

/// What is known of the rate, feet per second.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Rate {
    /// It begins with the next altitude.
    #[default]
    Unknown,
    /// Measured since the altitude was `from_ft`, `for_s` ago.
    Measured {
        from_ft: f64,
        for_s: f64,
    },
    Known(f64),
}

impl Climb {
    /// The vertical speed, feet per minute, with the pressure altitude at `now_ft`, `dt_s` after
    /// the one before.
    ///
    /// It begins anew when the power comes on, after a gap and after a jump. A real unit has been
    /// running before, and has its rate already; so this one then takes the rate `begins_at`, feet
    /// per minute, that the satellite receiver has at that moment. Without one it tells zero for
    /// half a second, and then the rate it has measured in that time.
    pub fn follow(&mut self, now_ft: f64, dt_s: f64, begins_at: Option<f64>) -> f64 {
        let moved_ft = self
            .altitude_ft
            .replace(now_ft)
            .map(|before| now_ft - before);
        let limit_ft = JUMP_FT_S * dt_s;
        let goes_on =
            moved_ft.is_some_and(|moved| dt_s <= 0.0 || (-limit_ft..=limit_ft).contains(&moved));
        let before = if goes_on { self.rate } else { Rate::Unknown };
        self.rate = match before {
            Rate::Unknown => begins_at.map_or(
                Rate::Measured {
                    from_ft: now_ft,
                    for_s: 0.0,
                },
                |fpm| Rate::Known(fpm / SECONDS_PER_MINUTE),
            ),
            Rate::Measured { from_ft, for_s } if for_s + dt_s < START_S => Rate::Measured {
                from_ft,
                for_s: for_s + dt_s,
            },
            Rate::Measured { from_ft, for_s } => Rate::Known((now_ft - from_ft) / (for_s + dt_s)),
            Rate::Known(rate) if dt_s > 0.0 => {
                let measured = moved_ft.unwrap_or_default() / dt_s;
                Rate::Known(rate + (measured - rate) * (dt_s / OVER_S).min(1.0))
            }
            Rate::Known(rate) => Rate::Known(rate),
        };
        self.told_fpm()
    }

    /// The pressure altitude, feet, and the vertical speed, feet per minute, if it has gone on at
    /// that for `dt_s` and cannot be measured. A rate that is not known yet begins anew after it.
    pub fn reckon(&mut self, dt_s: f64) -> Option<[f64; 2]> {
        let mut altitude_ft = self.altitude_ft?;
        if let Rate::Known(rate) = self.rate {
            altitude_ft += rate * dt_s;
        } else {
            self.rate = Rate::Unknown;
        }
        self.altitude_ft = Some(altitude_ft);
        Some([altitude_ft, self.told_fpm()])
    }

    fn told_fpm(&self) -> f64 {
        match self.rate {
            Rate::Known(rate) => rate * SECONDS_PER_MINUTE,
            Rate::Unknown | Rate::Measured { .. } => 0.0,
        }
    }
}

//! The mouse in the cockpit, as a finger on the picture.

#[cfg(test)]
mod tests;

use crate::{Phase, Said};

/// The mouse over a screen in the cockpit.
///
/// Simulators count the texels of a screen from its lower left corner, and lose the mouse when
/// it leaves the screen with its button down. The panel counts pixels from the upper left
/// corner, and a finger that went down is lifted somewhere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hand {
    size: [u32; 2],
    /// Where on the picture it was last.
    at: [f32; 2],
    over: bool,
    down: bool,
}

impl Hand {
    /// A mouse that is not over the screen, which is `size` texels large.
    #[must_use]
    pub const fn over(size: [u32; 2]) -> Self {
        Self {
            size,
            at: [0.0; 2],
            over: false,
            down: false,
        }
    }

    /// Notes the texel the mouse is over, or that it is not over the screen.
    pub fn point(&mut self, texel: Option<[i32; 2]>) {
        self.over = texel.is_some();
        if let Some([x, y]) = texel {
            let [width, height] = self.size.map(|side| side as f32);
            self.at = [
                (x as f32 + 0.5).clamp(0.0, width),
                (height - y as f32 - 0.5).clamp(0.0, height),
            ];
        }
    }

    /// Whether clicks belong to the screen: the mouse is over it, or its button went down on it.
    #[must_use]
    pub const fn takes_clicks(&self) -> bool {
        self.over || self.down
    }

    /// The button goes down.
    pub const fn press(&mut self) -> Option<Said> {
        if !self.over || self.down {
            return None;
        }
        self.down = true;
        Some(self.touch(Phase::Down))
    }

    /// The mouse moves with its button down.
    #[must_use]
    pub const fn drag(&self) -> Option<Said> {
        if self.down && self.over {
            Some(self.touch(Phase::Move))
        } else {
            None
        }
    }

    /// The button comes up, or with [`Phase::Cancel`] the screen is no longer ours.
    pub fn lift(&mut self, phase: Phase) -> Option<Said> {
        std::mem::take(&mut self.down).then(|| self.touch(phase))
    }

    /// The wheel is turned by `rows`, away from the hand positive.
    #[must_use]
    pub const fn turn_wheel(&self, rows: i32) -> Option<Said> {
        if !self.over || rows == 0 {
            return None;
        }
        Some(Said::Wheel {
            at: self.at,
            rows: rows as f32,
        })
    }

    const fn touch(&self, phase: Phase) -> Said {
        Said::Touch { phase, at: self.at }
    }
}

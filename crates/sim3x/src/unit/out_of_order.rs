//! What stands where the display cannot draw what it should.
//!
//! An old picture looks like a working instrument. A red cross does not, so nothing that
//! failed to be drawn is ever left standing as it last was.

use sim_glass::{Canvas, GlassError, LayerId, Rect, Theme, UnitFrame};

use super::DisplayUnit;
use super::page::layers::crossed;
use super::painter::{Painter, SCREEN};

/// Width of the cross's lines, pixels.
const WIDE: f32 = 5.0;

/// Crosses out all of `pane`.
pub(super) fn cross(c: &mut Canvas<'_>, pane: Rect) {
    c.layer(LayerId::Failure);
    c.fill(pane, Theme::BLACK);
    crossed(c, pane.inset(WIDE), WIDE);
}

impl DisplayUnit {
    /// The whole screen crossed out, for when a frame of [`draw`](Self::draw) could not be
    /// shown. Until the next one that can, the keys still work and nothing else does.
    ///
    /// # Errors
    ///
    /// When even that is refused.
    pub fn out_of_order(&mut self) -> Result<UnitFrame, GlassError> {
        self.blind = true;
        self.hits.clear();
        self.projection = None;
        let mut p = Painter::new(&mut self.buffers, None);
        p.scene(|ui| cross(ui.canvas, SCREEN))?;
        Ok(p.frame)
    }

    /// Why a part of the last picture is crossed out.
    #[must_use]
    pub const fn refused(&self) -> Option<GlassError> {
        self.refused
    }
}

//! Collects the scenes and maps of a frame, and what pressing each part of them does.

use sim_glass::{
    CanvasBuffers, GlassError, HitRegion, MapView, Point, Rect, SceneSlot, Ui, UnitFrame,
};

use super::act::Act;
use super::out_of_order;
use super::page::Shading;

/// Patches that fit in one scene even when no two neighbours share a colour.
const PATCHES: usize = 1_400;

/// The whole screen.
pub(crate) const SCREEN: Rect = Rect::new(0.0, 0.0, 1_280.0, 768.0);

/// The part of the screen that is drawn on. It is shown whole or crossed out.
#[derive(Debug, Clone, Copy)]
struct Pane {
    rect: Rect,
    /// Where the regions that can be pressed on it begin.
    hits_from: usize,
    crossed: bool,
}

impl Pane {
    const fn new(rect: Rect, hits_from: usize) -> Self {
        Self {
            rect,
            hits_from,
            crossed: false,
        }
    }
}

/// A frame being drawn. Everything is placed in the screen's own pixels.
pub(crate) struct Painter<'u> {
    pub(crate) buffers: &'u mut CanvasBuffers,
    pub(crate) hits: Vec<HitRegion<Act>>,
    pub(crate) pressed: Option<Point>,
    pub(crate) frame: UnitFrame,
    /// The sheet drawn on.
    sheet: usize,
    pane: Pane,
    /// Why a part was crossed out.
    pub(crate) refused: Option<GlassError>,
}

impl<'u> Painter<'u> {
    /// Starts a frame.
    pub(crate) fn new(buffers: &'u mut CanvasBuffers, pressed: Option<Point>) -> Self {
        Self {
            buffers,
            hits: Vec::new(),
            pressed,
            frame: UnitFrame {
                size: super::SCREEN_PX,
                brightness: 1.0,
                ..UnitFrame::default()
            },
            sheet: 0,
            pane: Pane::new(SCREEN, 0),
            refused: None,
        }
    }

    /// Goes on over a finished frame.
    pub(crate) const fn over(buffers: &'u mut CanvasBuffers, frame: UnitFrame) -> Self {
        Self {
            buffers,
            hits: Vec::new(),
            pressed: None,
            frame,
            sheet: 1,
            pane: Pane::new(SCREEN, 0),
            refused: None,
        }
    }

    /// Goes on over everything drawn so far: the maps that follow cover it.
    pub(crate) const fn next_sheet(&mut self) {
        self.sheet = 1;
    }

    /// Goes on with what stands in `rect`.
    pub(crate) const fn pane(&mut self, rect: Rect) {
        self.pane = Pane::new(rect, self.hits.len());
    }

    /// Adds a scene over what is drawn so far. If it cannot be drawn, the pane it is part
    /// of is crossed out and the others go on.
    ///
    /// # Errors
    ///
    /// When not even the cross can be drawn.
    pub(crate) fn scene(
        &mut self,
        draw: impl FnOnce(&mut Ui<'_, '_, Act>),
    ) -> Result<(), GlassError> {
        if self.pane.crossed {
            return Ok(());
        }
        let Err(refused) = self.add(draw) else {
            return Ok(());
        };
        self.refused.get_or_insert(refused);
        self.pane.crossed = true;
        // What is not seen cannot be pressed.
        self.hits.truncate(self.pane.hits_from);
        let rect = self.pane.rect;
        self.add(|ui| out_of_order::cross(ui.canvas, rect))
    }

    fn add(&mut self, draw: impl FnOnce(&mut Ui<'_, '_, Act>)) -> Result<(), GlassError> {
        let hits = &mut self.hits;
        let pressed = self.pressed;
        let scene = self
            .buffers
            .scene(|canvas| draw(&mut Ui::new(canvas, hits, pressed)))?;
        if let Some(sheet) = self.frame.sheets.get_mut(self.sheet) {
            sheet.scenes.push(SceneSlot {
                rect: SCREEN,
                scene,
            });
        }
        Ok(())
    }

    /// Colours patches of `rect`, in as many scenes as they fill.
    pub(crate) fn shade(&mut self, rect: Rect, shading: &Shading) -> Result<(), GlassError> {
        for part in shading.chunks(PATCHES) {
            self.scene(|ui| {
                ui.clip(rect, |ui| {
                    for (corners, colour) in part {
                        ui.canvas.polygon(corners, *colour);
                    }
                });
            })?;
        }
        Ok(())
    }

    /// Adds a map beneath the sheet's scenes.
    pub(crate) fn map(&mut self, view: MapView) {
        if let Some(sheet) = self.frame.sheets.get_mut(self.sheet) {
            sheet.maps.push(view);
        }
    }
}

//! Pictures of the places, drawn on no screen.

use std::path::{Path, PathBuf};

use sim_glass::{Faces, UnitFrame};
use sim_glass_view::UnitView;
use sim_render::HeadlessGpu;
use sim3x::unit::SCREEN_PX;
use sim3x_panel::pixels_blocking;

use super::error::WalkError;

/// Draws frames to files. Their maps stay black: a walk is about what is lettered and pressed.
pub(super) struct Camera {
    gpu: HeadlessGpu,
    view: UnitView,
    folder: PathBuf,
}

impl Camera {
    /// One whose pictures go to the folder `pictures` in `out`.
    pub(super) fn new_blocking(out: &Path) -> Result<Self, WalkError> {
        let folder = out.join("pictures");
        std::fs::create_dir_all(&folder).map_err(WalkError::file(&folder))?;
        let gpu = pollster::block_on(HeadlessGpu::new())?;
        let faces = Faces::load()?;
        let view = pollster::block_on(UnitView::new(&gpu.device, faces, SCREEN_PX))?;
        Ok(Self { gpu, view, folder })
    }

    /// Draws `frame` as the picture with this `number`, and tells the name of its file.
    pub(super) fn take_blocking(
        &mut self,
        frame: &UnitFrame,
        number: usize,
    ) -> Result<String, WalkError> {
        let gpu = (&self.gpu.device, &self.gpu.queue);
        let mut encoder = gpu
            .0
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("place of a walk"),
            });
        self.view.encode(gpu.0, gpu.1, &mut encoder, frame, &[])?;
        gpu.1.submit([encoder.finish()]);
        let rows = pixels_blocking(gpu, self.view.screen(), SCREEN_PX)?;
        let name = format!("{number:04}.png");
        let [width, height] = SCREEN_PX;
        let kind = image::ColorType::Rgba8;
        image::save_buffer(self.folder.join(&name), &rows, width, height, kind)?;
        Ok(name)
    }
}

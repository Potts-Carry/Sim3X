//! Pictures of the screen that the crew saves by holding `MENU`.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::codecs::png::PngEncoder;
use image::error::{LimitError, LimitErrorKind};
use image::{ExtendedColorType, ImageEncoder, ImageError, ImageFormat, ImageReader};
use sim_core::SensorIntrinsics;
use sim_render::{
    APERTURE_COLOUR_FORMAT, CompositorPass, CompositorTarget, OffscreenAperture, OverlayQuad,
    PinholeProjection, RenderError, ViewportRect,
};

use super::{StorageError, at, folder_blocking, regret};
use crate::{Gpu, Panel};

/// The most pictures a card holds: devices of the network may fill it.
const MOST: u32 = 500;
/// No screen is larger than this, pixels.
const LARGEST_PX: u32 = 8_192;

/// Writes the picture `png` to the first free number in `folder`.
pub(super) fn keep_blocking(png: &[u8], folder: &Path) -> Result<PathBuf, StorageError> {
    check(png)?;
    folder_blocking(folder).map_err(at(folder))?;
    let mut paths = (1..=MOST).map(|number| folder.join(format!("screenshot-{number:04}.png")));
    let free = paths.find(|path| !path.exists());
    let path = free.ok_or_else(|| StorageError::Pictures {
        path: folder.to_owned(),
    })?;
    std::fs::write(&path, png).map_err(at(&path))?;
    Ok(path)
}

/// Whether `png` begins as a picture of a screen does. Nobody here looks at the rest.
fn check(png: &[u8]) -> Result<(), StorageError> {
    let file = ImageReader::with_format(Cursor::new(png), ImageFormat::Png);
    let (width, height) = file.into_dimensions()?;
    if width.max(height) > LARGEST_PX {
        let limit = LimitErrorKind::DimensionError;
        return Err(ImageError::Limits(LimitError::from_kind(limit)).into());
    }
    Ok(())
}

/// The file of a picture of the screen of `panel` as it was last drawn, if the crew asked for
/// one since this was last called.
pub fn asked_picture_blocking(panel: &mut Panel, gpu: Gpu<'_>) -> Option<Vec<u8>> {
    if !panel.take_screenshot_request() {
        return None;
    }
    let (screen, size) = panel.screen();
    png_blocking(gpu, screen, size)
        .inspect_err(|error| regret(error, "there is no picture of the screen"))
        .ok()
}

fn png_blocking(
    gpu: Gpu<'_>,
    screen: &wgpu::TextureView,
    size: [u32; 2],
) -> Result<Vec<u8>, StorageError> {
    let rows = pixels_blocking(gpu, screen, size)?;
    let ([width, height], kind) = (size, ExtendedColorType::Rgba8);
    let mut png = Vec::new();
    PngEncoder::new(&mut png).write_image(&rows, width, height, kind)?;
    Ok(png)
}

/// The tightly packed RGBA rows of `screen`, which is `size` pixels large, top first. What
/// the graphics processor shows cannot be read itself, so it is shown to a camera that can.
///
/// # Errors
///
/// When the graphics processor cannot draw it or does not give it back.
pub fn pixels_blocking(
    (device, queue): Gpu<'_>,
    screen: &wgpu::TextureView,
    size: [u32; 2],
) -> Result<Vec<u8>, RenderError> {
    let [width, height] = size;
    let intrinsics = SensorIntrinsics {
        width,
        height,
        fx: f64::from(width),
        fy: f64::from(width),
        cx: f64::from(width) / 2.0,
        cy: f64::from(height) / 2.0,
    };
    let camera = OffscreenAperture::new(device, PinholeProjection::new(intrinsics, 1.0)?)?;
    let pass = pollster::block_on(CompositorPass::new(device, APERTURE_COLOUR_FORMAT))?;
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("picture of the screen"),
    });
    // The camera copies its depth too, which nothing else here gives a value.
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: camera.depth_view(),
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(0.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    });
    pass.encode(
        device,
        queue,
        &mut encoder,
        CompositorTarget {
            view: camera.colour_view(),
            clear: Some(wgpu::Color::BLACK),
            size_px: size,
        },
        &[OverlayQuad::vector_overlay(ViewportRect::FULL, screen)],
    );
    queue.submit([encoder.finish()]);
    Ok(camera.read_blocking(device, queue)?.rgba8)
}

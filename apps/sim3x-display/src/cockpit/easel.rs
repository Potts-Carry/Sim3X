//! Draws the panel for a cockpit's screen, and gives the picture as rows of pixels.
//!
//! The panel's own pictures are for the graphics processor alone, so they are composed on one
//! that can be read, as the pictures the crew saves are. The rows go to the screen in the
//! cockpit and are kept nowhere. Or they are composed on a texture that the cockpit has opened,
//! and there are no rows.

use std::path::PathBuf;
use std::sync::mpsc::channel;

use sim_glass::Point;
use sim_glass_maps::{Charts, MapSources};
use sim_maplibre::HostGpu;
use sim_render::{APERTURE_COLOUR_FORMAT, CompositorPass, CompositorTarget, HeadlessGpu};
use sim3x::face::{FACE_PX, SCREEN};
use sim3x_cockpit::{Device, Offer};
use sim3x_panel::{GlassSize, Panel, Shown};

use super::lender::Lender;
use crate::error::DisplayError;
use crate::session::Session;
use crate::stage::maps_or_none;

/// The left, top, right and bottom edges of the part of the face that is shown: the screen, and
/// the knobs, the keys and the credits of the maps below it. The mode controller above is left
/// out, and the case beside the screen, so that the rest is as wide to its height as the
/// screens of cockpits are, 4 to 3.
const PART: [f32; 4] = [
    SCREEN.x,
    FACE_PX[1] as f32 - 960.0,
    SCREEN.x + SCREEN.w,
    FACE_PX[1] as f32,
];
/// Bytes of a pixel.
const PIXEL: u32 = 4;

/// What the picture is composed on, and read from.
struct Canvas {
    size: [u32; 2],
    colour: wgpu::Texture,
    view: wgpu::TextureView,
    /// Where a picture lies for the program, its rows padded as the device wants them.
    read: wgpu::Buffer,
    stride: u32,
}

impl Canvas {
    fn new(device: &wgpu::Device, size: [u32; 2]) -> Self {
        let [width, height] = size;
        let colour = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cockpit picture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: APERTURE_COLOUR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let stride = (width * PIXEL).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        Self {
            size,
            view: colour.create_view(&wgpu::TextureViewDescriptor::default()),
            colour,
            read: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("cockpit picture to read"),
                size: u64::from(stride) * u64::from(height),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            }),
            stride,
        }
    }

    fn copy(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.copy_texture_to_buffer(
            self.colour.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.read,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.stride),
                    rows_per_image: None,
                },
            },
            self.colour.size(),
        );
    }

    /// Reads the picture that was copied last into `rgba`, the top row first.
    fn read_blocking(&self, device: &wgpu::Device, rgba: &mut Vec<u8>) -> Result<(), DisplayError> {
        let (tell, told) = channel();
        self.read.map_async(wgpu::MapMode::Read, .., move |mapped| {
            // Nobody listens only if the wait below has failed.
            tell.send(mapped).ok();
        });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(failed)?;
        told.recv().map_err(failed)?.map_err(failed)?;
        rgba.clear();
        let width = (self.size[0] * PIXEL) as usize;
        let rows = self.read.get_mapped_range(..).map_err(failed)?;
        for row in rows.chunks(self.stride as usize) {
            rgba.extend_from_slice(row.get(..width).unwrap_or(row));
        }
        drop(rows);
        self.read.unmap();
        Ok(())
    }
}

fn failed(why: impl std::fmt::Display) -> DisplayError {
    DisplayError::ReadBack(why.to_string())
}

/// The panel, and what its picture is made with.
pub(super) struct Easel {
    gpu: HostGpu,
    /// Lends textures of `gpu`, if it can.
    lender: Option<Lender>,
    panel: Panel,
    compositor: CompositorPass,
    canvas: Option<Canvas>,
    rgba: Vec<u8>,
    /// Where map tiles are kept.
    tiles: PathBuf,
}

impl Easel {
    /// The panel without maps until it is given charts. Map tiles are kept in the folder
    /// `tiles`.
    pub(super) fn new(tiles: PathBuf) -> Result<Self, DisplayError> {
        let (gpu, lender) = match Lender::open_blocking() {
            Some((gpu, lender)) => (gpu, Some(lender)),
            None => (any_gpu_blocking()?, None),
        };
        let mut panel = pollster::block_on(Panel::new(&gpu.device))?;
        panel.set_size(GlassSize::Whole);
        let compositor = CompositorPass::new(&gpu.device, APERTURE_COLOUR_FORMAT);
        Ok(Self {
            compositor: pollster::block_on(compositor)?,
            gpu,
            lender,
            panel,
            canvas: None,
            rgba: Vec::new(),
            tiles,
        })
    }

    pub(super) const fn panel(&mut self) -> &mut Panel {
        &mut self.panel
    }

    /// Draws the maps anew, those of the window, with `charts` among them.
    pub(super) fn use_charts(&mut self, charts: Charts) {
        let sources = MapSources::real_world().with_charts(charts);
        let maps = maps_or_none(self.gpu.clone(), &self.tiles, sources);
        self.panel.use_maps(maps);
    }

    /// Places the panel in a picture of `size`.
    pub(super) fn stand_in(&mut self, size: [u32; 2]) {
        self.panel.stand_in(size, margins(size));
    }

    /// The pixel of the picture over a place on the panel's face.
    pub(super) fn pixel_of(&self, on_face: Point) -> [f64; 2] {
        self.panel
            .window_px_of([on_face.x - SCREEN.x, on_face.y - SCREEN.y])
    }

    /// Saves a picture of the screen if the crew asked for one.
    pub(super) fn save_picture_blocking(&mut self, session: &Session) {
        session.picture_blocking(&mut self.panel, (&self.gpu.device, &self.gpu.queue));
    }

    /// Draws the avionics in a picture of `size`, in which the panel [stands](Self::stand_in),
    /// and gives its rows of pixels, the top one first.
    pub(super) fn draw_blocking(
        &mut self,
        size: [u32; 2],
        shown: Shown<'_>,
    ) -> Result<&[u8], DisplayError> {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let canvas = match self.canvas.take().filter(|canvas| canvas.size == size) {
            Some(canvas) => canvas,
            None => Canvas::new(device, size),
        };
        let canvas = self.canvas.insert(canvas);
        let painter = (&mut self.panel, &mut self.compositor);
        let mut encoder = compose(&self.gpu, painter, (&canvas.view, size), shown);
        canvas.copy(&mut encoder);
        queue.submit([encoder.finish()]);
        canvas.read_blocking(device, &mut self.rgba)?;
        Ok(&self.rgba)
    }

    /// Which graphics processor it is, if its textures can be lent.
    pub(super) fn lends(&self) -> Option<Device> {
        self.lender.as_ref().map(Lender::device)
    }

    /// Makes textures of `size` for another cockpit to open, in place of those before.
    pub(super) fn lend(&mut self, size: [u32; 2]) -> Option<Offer> {
        self.lender.as_mut()?.lend(size)
    }

    /// Lets go of the textures that were lent.
    pub(super) fn let_go(&mut self) {
        if let Some(lender) = &mut self.lender {
            lender.let_go();
        }
    }

    /// Draws like [`draw_blocking`](Self::draw_blocking), but into the texture at `place`, which
    /// is of `size` and is handed over when it is finished.
    pub(super) fn draw_lent_blocking(
        &mut self,
        (place, size): (u8, [u32; 2]),
        shown: Shown<'_>,
    ) -> Result<(), String> {
        let lender = self.lender.as_ref().ok_or("nothing can be lent")?;
        let view = lender.view(place).ok_or("there is no such texture")?;
        let painter = (&mut self.panel, &mut self.compositor);
        let encoder = compose(&self.gpu, painter, (view, size), shown);
        lender.finish_blocking(place, encoder)
    }
}

/// The graphics processor as the window has it.
fn any_gpu_blocking() -> Result<HostGpu, DisplayError> {
    let gpu = pollster::block_on(HeadlessGpu::new())?;
    Ok(HostGpu {
        instance: gpu.instance,
        adapter: gpu.adapter,
        device: gpu.device,
        queue: gpu.queue,
    })
}

/// Records the avionics in the picture that `view` shows. The commands that are returned are to
/// be submitted.
fn compose(
    gpu: &HostGpu,
    (panel, compositor): (&mut Panel, &mut CompositorPass),
    (view, size_px): (&wgpu::TextureView, [u32; 2]),
    shown: Shown<'_>,
) -> wgpu::CommandEncoder {
    let (device, queue) = (&gpu.device, &gpu.queue);
    panel.draw((device, queue), shown);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("cockpit picture"),
    });
    let target = CompositorTarget {
        view,
        clear: Some(wgpu::Color::BLACK),
        size_px,
    };
    compositor.encode(device, queue, &mut encoder, target, &panel.quads());
    encoder
}

/// The margins of a picture of `size` in which the part of the face that is shown fills the
/// middle, and the rest of the face lies outside.
fn margins(size: [u32; 2]) -> [f32; 4] {
    let [width, height] = size.map(|side| side as f32);
    let [left, top, right, bottom] = PART;
    let scale = (width / (right - left)).min(height / (bottom - top));
    let beside = (width - (right - left) * scale) / 2.0;
    let above = (height - (bottom - top) * scale) / 2.0;
    [
        beside - left * scale,
        above - top * scale,
        beside - (FACE_PX[0] as f32 - right) * scale,
        above - (FACE_PX[1] as f32 - bottom) * scale,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_part_that_is_shown_fills_a_screen_of_four_to_three() {
        let [left, top, right, bottom] = PART;
        assert_eq!((right - left) / (bottom - top), 4.0 / 3.0);
        // The knobs, 62 pixels around their middles, are on it with the credits.
        assert!(left < 50.0 && right > 1_310.0 && top < SCREEN.y);
        let near = |found: [f32; 4], expected: [f32; 4]| {
            let pairs = found.into_iter().zip(expected);
            pairs.for_each(|(a, b)| assert!((a - b).abs() < 1e-3, "{found:?}"));
        };
        near(margins([1_024, 768]), [-32.0, -137.6, -32.0, 0.0]);
        near(margins([1_280, 960]), [-40.0, -172.0, -40.0, 0.0]);
        // A wide screen has the panel in its middle.
        near(margins([1_480, 960]), [60.0, -172.0, 60.0, 0.0]);
    }
}

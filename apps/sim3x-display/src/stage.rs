//! The window with the panel in it.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sim_glass::{Faces, TouchPhase};
use sim_glass_maps::{Charts, GlassMaps, MapSources};
use sim_maplibre::{CockpitDeviceTier, HostGpu, HybridTileLoader, SharedMapRuntime};
use sim_render::{FrameOutcome, Renderer};
use sim3x_panel::{GlassSize, Panel, standard_margin_px};
use tracing::warn;
use winit::window::Window;

use crate::error::DisplayError;
use crate::notice::{Ask, Notice};
use crate::session::Session;

/// How bright the panel stays behind the card while it shows nothing live.
const DIMMED: f32 = 0.25;

/// The window, and all that is drawn in it.
pub(crate) struct Stage {
    window: Arc<Window>,
    /// There is none while the graphics device is lost.
    renderer: Option<Renderer>,
    lost: Lost,
    panel: Panel,
    notice: Notice,
    /// Where map tiles are kept.
    tiles: PathBuf,
    /// The charts its maps were last given.
    charts: Option<Charts>,
    /// The panel has been drawn, so there is a last picture.
    drawn: bool,
}

/// Why the graphics device was lost, once it was.
#[derive(Clone, Default)]
struct Lost(Arc<Mutex<Option<String>>>);

impl Lost {
    /// Hears from `device`. Nothing else tells: its frames are only refused.
    fn of(device: &wgpu::Device) -> Self {
        let lost = Self::default();
        let slot = lost.clone();
        device.set_device_lost_callback(move |reason, message| {
            let why = format!("the graphics device was lost ({reason:?}): {message}");
            *slot.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(why);
        });
        lost
    }

    fn why(&self) -> Option<String> {
        let why = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        why.clone()
    }
}

/// How much of the device the map engine may use.
const TIER: CockpitDeviceTier = if cfg!(target_os = "ios") {
    CockpitDeviceTier::Handheld
} else {
    CockpitDeviceTier::Desktop
};

impl Stage {
    /// The panel in `window`, without maps until it is given charts. Map tiles are kept in
    /// the folder `tiles`.
    pub(crate) fn new(window: Arc<Window>, tiles: PathBuf) -> Result<Self, DisplayError> {
        let renderer = renderer(&window)?;
        let mut panel = pollster::block_on(Panel::new(renderer.device()))?;
        panel.set_size(GlassSize::Whole);
        let notice = pollster::block_on(Notice::new(renderer.device(), Faces::load()?))?;
        Ok(Self {
            window,
            lost: Lost::of(renderer.device()),
            renderer: Some(renderer),
            panel,
            notice,
            tiles,
            charts: None,
            drawn: false,
        })
    }

    /// Makes all that was on the graphics device anew on another one. The panel stays on its
    /// page.
    pub(crate) fn renew(&mut self) -> Result<(), DisplayError> {
        // A window has one surface at a time.
        self.renderer = None;
        self.drawn = false;
        let renderer = renderer(&self.window)?;
        self.lost = Lost::of(renderer.device());
        pollster::block_on(self.panel.move_to(renderer.device()))?;
        pollster::block_on(self.notice.move_to(renderer.device()))?;
        self.renderer = Some(renderer);
        if let Some(charts) = self.charts.take() {
            self.use_charts(charts);
        }
        Ok(())
    }

    /// Why the graphics device was lost, if it was.
    pub(crate) fn lost(&self) -> Option<String> {
        self.lost.why()
    }

    /// The size of the window, pixels: nothing while it is put away.
    pub(crate) fn size(&self) -> [u32; 2] {
        size(&self.window)
    }

    /// Draws the maps anew, with `charts` among them.
    pub(crate) fn use_charts(&mut self, charts: Charts) {
        self.charts = Some(charts.clone());
        let Some(renderer) = &self.renderer else {
            return;
        };
        let gpu = HostGpu {
            instance: renderer.instance().clone(),
            adapter: renderer.adapter().clone(),
            device: renderer.device().clone(),
            queue: renderer.queue().clone(),
        };
        let sources = MapSources::real_world().with_charts(charts);
        self.panel.use_maps(maps_or_none(gpu, &self.tiles, sources));
    }

    /// Asks the system for the next frame.
    pub(crate) fn go_on(&self) {
        self.window.request_redraw();
    }

    /// Draws the avionics `session` has, and what it is doing.
    pub(crate) fn draw(&mut self, session: &Session) -> Result<FrameOutcome, DisplayError> {
        let Some(renderer) = &mut self.renderer else {
            return Ok(FrameOutcome::Skipped);
        };
        let window = whole(&self.window);
        if renderer.surface_size() != window {
            renderer.resize(window[0], window[1]);
        }
        let margins = margins(&self.window, window);
        self.panel.stand_in(window, margins);
        let gpu = (renderer.device(), renderer.queue());
        self.notice.stand_in(gpu.0, window, margins[0])?;
        let shown = session.shown();
        if let Some(shown) = shown {
            self.panel.draw(gpu, shown);
            session.picture_blocking(&mut self.panel, gpu);
            self.drawn = true;
        } else {
            self.notice.show(true);
        }
        self.notice.draw(gpu, &session.status())?;
        let live = shown.is_some();
        let panel = self.panel.quads().map(|quad| sim_render::OverlayQuad {
            opacity: if live { 1.0 } else { DIMMED },
            ..quad
        });
        let mut quads: Vec<_> = panel.into_iter().filter(|_| self.drawn).collect();
        quads.push(self.notice.quad());
        Ok(renderer.render_composite(None, &quads)?)
    }

    /// Gives a finger, or the mouse with its button down, to what is under it.
    pub(crate) fn finger(
        &mut self,
        session: &mut Session,
        (id, phase, at_px): (u32, TouchPhase, [f64; 2]),
        now: Duration,
    ) {
        if !self.panel.takes(id, phase, at_px) || self.notice.covers(at_px) {
            if let Some(ask) = self.notice.finger(id, phase, at_px, now) {
                self.answer(session, ask);
            }
            // A finger that went down on the panel is still the panel's.
            if !self.panel.takes(id, phase, at_px) || phase == TouchPhase::Down {
                return;
            }
        }
        let Some(shown) = session.shown() else {
            return;
        };
        for action in self.panel.finger(id, phase, at_px, shown) {
            session.work(action);
        }
    }

    /// Turns what is under a pixel by the mouse wheel.
    pub(crate) fn scroll(&mut self, session: &mut Session, at_px: [f64; 2], rows: f64) {
        let actions = match session.shown() {
            Some(shown) if !self.notice.covers(at_px) => self.panel.scroll(at_px, rows, shown),
            _ => return,
        };
        for action in actions {
            session.work(action);
        }
    }

    /// Lets keys that are held count as held.
    pub(crate) fn hold(&mut self, session: &mut Session) {
        let actions = session.shown().map(|shown| self.panel.held(shown));
        for action in actions.into_iter().flatten() {
            session.work(action);
        }
    }

    fn answer(&mut self, session: &mut Session, ask: Ask) {
        match ask {
            Ask::Open => self.notice.show(true),
            Ask::Close => self.notice.show(false),
            Ask::Look => session.look(),
            Ask::Demonstrate => {
                session.demonstrate();
                self.notice.show(false);
            }
            Ask::Call(address) => session.call(&address),
            Ask::Write(sign) => self.notice.write(sign),
        }
    }

    /// Puts the card away, for a simulator that was just reached.
    pub(crate) const fn show_panel(&mut self) {
        self.notice.show(false);
    }
}

fn renderer(window: &Arc<Window>) -> Result<Renderer, DisplayError> {
    let [width, height] = whole(window);
    let mut renderer = pollster::block_on(Renderer::new(Arc::clone(window), width, height))?;
    renderer.set_backdrop(wgpu::Color::BLACK);
    Ok(renderer)
}

/// The maps of a panel from `sources`, with tiles kept in the folder `tiles`; without them it
/// crosses every map out.
pub(crate) fn maps_or_none(gpu: HostGpu, tiles: &Path, sources: MapSources) -> Option<GlassMaps> {
    maps(gpu, tiles, sources)
        .inspect_err(|error| {
            warn!(
                error = error as &dyn std::error::Error,
                "the panel has no maps"
            );
        })
        .ok()
}

fn maps(gpu: HostGpu, tiles: &Path, sources: MapSources) -> Result<GlassMaps, DisplayError> {
    let loader = HybridTileLoader::new(None, Some(tiles.to_owned())).into_shared_loader();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let runtime = SharedMapRuntime::new(gpu, TIER, format, Some(loader))?;
    Ok(GlassMaps::new(runtime, sources)?)
}

/// The size of all of the window, pixels. A tablet counts only what its system leaves free
/// as the inside.
fn size(window: &Window) -> [u32; 2] {
    let size = if cfg!(target_os = "ios") {
        window.outer_size()
    } else {
        window.inner_size()
    };
    [size.width, size.height]
}

/// The same, and at least a pixel.
fn whole(window: &Window) -> [u32; 2] {
    size(window).map(|px| px.max(1))
}

/// The left, top, right and bottom margins: the panel's own, or what the system keeps for
/// itself where that is more.
fn margins(window: &Window, [width, height]: [u32; 2]) -> [f32; 4] {
    let own = standard_margin_px([width, height]);
    let free = window.inner_size();
    let (Ok(inner), Ok(outer)) = (window.inner_position(), window.outer_position()) else {
        return [own; 4];
    };
    if cfg!(not(target_os = "ios")) {
        return [own; 4];
    }
    let (left, top) = (inner.x - outer.x, inner.y - outer.y);
    let right = width as i32 - left - free.width as i32;
    let bottom = height as i32 - top - free.height as i32;
    [left, top, right, bottom].map(|kept| own.max(kept as f32))
}

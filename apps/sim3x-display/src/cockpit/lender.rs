//! The graphics processor the panel is drawn on, when it can lend textures to the cockpit.

use sim_glass_shared::{SharedGpu, SharedTextures};
use sim_maplibre::HostGpu;
use sim3x_cockpit::{Device, Offer, Texture};
use tracing::{info, warn};

/// One the cockpit shows, one it goes on to, and one to draw into meanwhile.
const TEXTURES: usize = 3;

/// It and the textures that are lent.
pub(super) struct Lender {
    gpu: SharedGpu,
    textures: Option<SharedTextures>,
}

impl Lender {
    /// Opens the graphics processor so that it can lend textures, or says in the log why it
    /// cannot.
    pub(super) fn open_blocking() -> Option<(HostGpu, Self)> {
        let gpu = SharedGpu::open_blocking()
            .inspect_err(|error| info!(%error, "no textures can be shared with the cockpit"))
            .ok()?;
        let host = HostGpu {
            instance: gpu.instance.clone(),
            adapter: gpu.adapter.clone(),
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
        };
        let lender = Self {
            gpu,
            textures: None,
        };
        Some((host, lender))
    }

    /// Which graphics processor it is.
    pub(super) const fn device(&self) -> Device {
        self.gpu.uuid()
    }

    /// Makes textures of `size` in place of those before, for another cockpit to open.
    pub(super) fn lend(&mut self, size: [u32; 2]) -> Option<Offer> {
        self.textures = None;
        let textures = SharedTextures::new(&self.gpu, size, TEXTURES)
            .inspect_err(|error| warn!(%error, "the picture goes through main memory"))
            .ok()?;
        let lent = textures.lent().into_iter().map(|lent| Texture {
            bytes: lent.bytes,
            memory: lent.memory,
            semaphore: lent.semaphore,
        });
        let offer = Offer {
            process: std::process::id(),
            textures: lent.collect(),
        };
        self.textures = Some(textures);
        Some(offer)
    }

    /// Lets go of what was lent. A cockpit that has opened it keeps it for itself.
    pub(super) fn let_go(&mut self) {
        self.textures = None;
    }

    /// What to draw into for the texture at `place`.
    pub(super) fn view(&self, place: u8) -> Option<&wgpu::TextureView> {
        self.textures.as_ref()?.view(usize::from(place))
    }

    /// Submits `encoder`, which draws into the texture at `place`, and hands the texture over
    /// when it is finished.
    pub(super) fn finish_blocking(
        &self,
        place: u8,
        encoder: wgpu::CommandEncoder,
    ) -> Result<(), String> {
        let textures = self.textures.as_ref().ok_or("nothing is lent")?;
        let finished = textures.finish_blocking(usize::from(place), encoder);
        finished.map_err(|error| error.to_string())
    }
}

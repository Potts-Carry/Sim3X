//! Where no textures can be lent: there is no [`Lender`], and every picture goes through main
//! memory.

use sim_maplibre::HostGpu;
use sim3x_cockpit::{Device, Offer};

/// There is none.
pub(super) enum Lender {}

impl Lender {
    pub(super) const fn open_blocking() -> Option<(HostGpu, Self)> {
        None
    }

    pub(super) const fn device(&self) -> Device {
        match *self {}
    }

    pub(super) const fn lend(&mut self, _: [u32; 2]) -> Option<Offer> {
        match *self {}
    }

    pub(super) const fn let_go(&mut self) {
        match *self {}
    }

    pub(super) const fn view(&self, _: u8) -> Option<&wgpu::TextureView> {
        match *self {}
    }

    pub(super) fn finish_blocking(&self, _: u8, _: wgpu::CommandEncoder) -> Result<(), String> {
        match *self {}
    }
}

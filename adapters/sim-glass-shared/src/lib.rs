//! Textures that a display unit's frames are drawn into and another program on the same computer
//! can open, so that no picture goes through main memory.
//!
//! The other program is a simulator that shows the unit in its cockpit. Both have to use the
//! same graphics processor. `wgpu` neither opens a device that can lend its textures nor makes
//! such textures, so this does it with Vulkan. What it offers is safe to call and has nothing of
//! Vulkan in it. It knows nothing of the unit or of the simulator.
//!
//! This and the plugin for X-Plane are the only crates of the repository in which unsafe code is
//! allowed, and only the display may depend on this one. `gpu` opens the device,
//! and `textures` makes what is lent.
//!
//! It is for Windows, and empty on every other system.

#[cfg(windows)]
mod error;
#[cfg(windows)]
mod gpu;
#[cfg(windows)]
mod textures;

#[cfg(windows)]
pub use error::SharedError;
#[cfg(windows)]
pub use gpu::SharedGpu;
#[cfg(windows)]
pub use textures::{Lent, SharedTextures};

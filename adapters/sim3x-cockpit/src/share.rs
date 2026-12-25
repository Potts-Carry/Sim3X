//! What the two ends say of textures whose memory on the graphics processor both of them have,
//! so that no picture goes through main memory.
//!
//! This only carries numbers: making the textures and opening them is for others. A link always
//! begins with pictures through main memory, and goes on with them unless the cockpit has
//! [named](crate::Screen::name_device) its device, the panel's program has made an [`Offer`] and
//! the cockpit has [taken](crate::Screen::answer) it.

/// The most textures of one offer.
pub const MOST_TEXTURES: usize = 4;

/// The graphics processor, by the UUID that Vulkan and OpenGL have for it.
pub type Device = [u8; 16];

/// One texture of an [`Offer`]: handles of the process that made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Texture {
    /// The size of its memory, bytes.
    pub bytes: u64,
    /// The handle of its memory.
    pub memory: u64,
    /// The handle of the semaphore that is signalled with each picture in it.
    pub semaphore: u64,
}

/// Textures of the size the cockpit asked for, four bytes to a pixel, for it to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The process whose handles they are.
    pub process: u32,
    /// The textures. Later they go by their places here.
    pub textures: Vec<Texture>,
}

/// A finished picture in a texture. The cockpit has to wait once on its semaphore, whether it
/// shows the picture or not, and to [free](crate::Screen::free) the texture afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ready {
    /// The place of the texture in the offer.
    pub texture: u8,
    /// The number of the picture. It goes up with each.
    pub number: u64,
}

/// What has come from the panel's program for the draw call.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Came {
    /// The link in which the textures before were offered has ended: let go of them.
    pub ended: bool,
    /// Textures to open, and to [answer](crate::Screen::answer) for.
    pub offer: Option<Offer>,
    /// The pictures finished since the last call, the newest one last.
    pub ready: Vec<Ready>,
}

/// What the cockpit shown to has said about sharing.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Sharing {
    /// Which cockpit it is. With another number everything offered before is void.
    pub cockpit: u32,
    /// The size of the picture it asks for, and of the textures it can open.
    pub size: [u32; 2],
    /// Its graphics processor, if it can open textures at all.
    pub device: Option<Device>,
    /// Whether it has taken the offer, once it has answered.
    pub taken: Option<bool>,
    /// The textures it has done with since this was last asked.
    pub freed: Vec<u8>,
}

//! The short-range radio link to the devices the crew brings aboard, such as a tablet.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::refusal::{LinkRefusal, Refusal};

/// The name a display shows to other devices until the crew gives it another.
const NAME: &str = "PFD1";
/// Letters a name can have.
pub const DEVICE_NAME: usize = 20;
/// Devices that can be connected at one time.
const CONNECTED: usize = 2;
/// Devices whose pairing is kept.
const PAIRED: usize = 10;
/// How long a search takes, seconds.
const SEARCH_S: f64 = 12.0;

/// The link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wireless {
    /// It is switched on.
    pub on: bool,
    /// The name other devices see.
    pub name: String,
    /// The devices that are paired, the last one last.
    pub paired: Vec<PairedDevice>,
    /// The devices the last search has found that are not paired.
    pub found: Vec<String>,
    /// What is going on.
    pub stage: LinkStage,
    /// The devices that can be heard now.
    near: Vec<String>,
    now_s: f64,
}

/// A device that is paired with the display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairedDevice {
    /// Its name.
    pub name: String,
    /// It connects by itself when it is near.
    pub reconnects: bool,
    /// How it stands with it.
    pub link: DeviceLink,
}

/// How a paired device stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DeviceLink {
    /// It is not connected.
    #[default]
    Apart,
    /// It is connected.
    Connected,
    /// The crew has disconnected it: it stays so until the crew connects it, or until it
    /// comes near again.
    Released,
}

/// What is going on with the link.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum LinkStage {
    /// Nothing but what is connected.
    #[default]
    Idle,
    /// Devices are searched for until this moment.
    Searching {
        /// Seconds since power came on.
        until_s: f64,
    },
    /// The crew is asked whether a device shows the same key.
    Asking {
        /// The device.
        device: String,
        /// The key, six figures.
        passkey: u32,
    },
}

/// What the crew does with the link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkCommand {
    /// Switches it on, which begins a search, or off.
    Switch(bool),
    /// Searches for devices.
    Search,
    /// Pairs with a device that was found.
    Pair(String),
    /// Says whether the device shows the same key.
    Confirm(bool),
    /// Connects a paired device.
    Connect(String),
    /// Disconnects a device, which stays paired.
    Disconnect(String),
    /// Lets a paired device connect by itself, or not.
    Reconnect(String, bool),
    /// Forgets a device.
    Forget(String),
    /// Forgets every device.
    ForgetAll,
    /// Changes the name other devices see.
    Rename(String),
    /// Switches it off, forgets every device and takes the first name back.
    RestoreDefault,
}

impl Default for Wireless {
    fn default() -> Self {
        Self {
            on: false,
            name: NAME.to_owned(),
            paired: Vec::new(),
            found: Vec::new(),
            stage: LinkStage::Idle,
            near: Vec::new(),
            now_s: 0.0,
        }
    }
}

impl Wireless {
    /// Whether `device` is connected, so that it can send a flight plan and be sent what the
    /// display knows.
    #[must_use]
    pub fn is_connected(&self, device: &str) -> bool {
        let mut paired = self.paired.iter();
        paired.any(|known| known.name == device && known.link == DeviceLink::Connected)
    }

    /// The link as power is applied again: it knows its devices and has to find them.
    pub(in crate::suite) fn restarted(self) -> Self {
        let mut link = Self {
            on: self.on,
            name: self.name,
            paired: self.paired,
            ..Self::default()
        };
        link.part();
        link
    }

    /// Follows the devices whose own link is on and that are `near` enough to be heard.
    pub(super) fn step(&mut self, near: &[String], now_s: f64) {
        if self.near != near {
            self.near = near.to_vec();
        }
        self.now_s = now_s;
        if !self.on {
            return;
        }
        let next = match &self.stage {
            LinkStage::Idle => None,
            LinkStage::Searching { until_s } => {
                let left_s = until_s - now_s;
                self.found = self.strangers();
                (!(0.0..=SEARCH_S).contains(&left_s) || left_s == 0.0).then_some(LinkStage::Idle)
            }
            LinkStage::Asking { device, .. } => (!near.contains(device)).then_some(LinkStage::Idle),
        };
        if let Some(next) = next {
            self.stage = next;
        }
        let mut free = CONNECTED.saturating_sub(self.connected());
        for device in &mut self.paired {
            device.link = match device.link {
                _ if !near.contains(&device.name) => DeviceLink::Apart,
                DeviceLink::Apart if device.reconnects && free > 0 => {
                    free = free.saturating_sub(1);
                    DeviceLink::Connected
                }
                link => link,
            };
        }
    }

    pub(super) fn command(&mut self, command: LinkCommand) -> Result<(), Refusal> {
        match command {
            LinkCommand::Switch(true) => {
                self.on = true;
                self.search();
            }
            LinkCommand::Switch(false) => self.switch_off(),
            LinkCommand::Search => {
                self.need_power()?;
                self.search();
            }
            LinkCommand::Pair(device) => self.ask(device)?,
            LinkCommand::Confirm(same) => self.answered(same)?,
            LinkCommand::Connect(device) => self.connect(&device)?,
            LinkCommand::Disconnect(device) => {
                let known = self.known(&device)?;
                if known.link == DeviceLink::Connected {
                    known.link = DeviceLink::Released;
                }
            }
            LinkCommand::Reconnect(device, on) => self.known(&device)?.reconnects = on,
            LinkCommand::Forget(device) => {
                self.known(&device)?;
                self.paired.retain(|known| known.name != device);
            }
            LinkCommand::ForgetAll => self.paired.clear(),
            LinkCommand::Rename(name) => {
                let letters = name.chars().count();
                let printed = name.chars().all(|letter| !letter.is_control());
                if name.trim().is_empty() || letters > DEVICE_NAME || !printed {
                    return Err(Refusal::ValueOutOfRange);
                }
                self.name = name;
            }
            LinkCommand::RestoreDefault => {
                *self = Self {
                    near: core::mem::take(&mut self.near),
                    now_s: self.now_s,
                    ..Self::default()
                };
            }
        }
        Ok(())
    }

    fn need_power(&self) -> Result<(), Refusal> {
        if self.on {
            Ok(())
        } else {
            Err(LinkRefusal::Off.into())
        }
    }

    fn need_near(&self, device: &str) -> Result<(), Refusal> {
        self.need_power()?;
        if self.near.iter().any(|near| near == device) {
            Ok(())
        } else {
            Err(LinkRefusal::NotNear.into())
        }
    }

    fn known(&mut self, device: &str) -> Result<&mut PairedDevice, Refusal> {
        let known = self.paired.iter_mut().find(|known| known.name == device);
        known.ok_or(Refusal::NoSuchItem)
    }

    fn connected(&self) -> usize {
        let paired = self.paired.iter();
        paired
            .filter(|known| known.link == DeviceLink::Connected)
            .count()
    }

    /// The devices around that are not paired.
    fn strangers(&self) -> Vec<String> {
        let near = self.near.iter();
        let strange = near.filter(|near| self.paired.iter().all(|known| known.name != **near));
        strange.cloned().collect()
    }

    fn search(&mut self) {
        self.found.clear();
        self.stage = LinkStage::Searching {
            until_s: self.now_s + SEARCH_S,
        };
    }

    fn part(&mut self) {
        for device in &mut self.paired {
            device.link = DeviceLink::Apart;
        }
    }

    fn switch_off(&mut self) {
        self.on = false;
        self.found.clear();
        self.stage = LinkStage::Idle;
        self.part();
    }

    fn ask(&mut self, device: String) -> Result<(), Refusal> {
        self.need_near(&device)?;
        if self.paired.iter().any(|known| known.name == device) {
            return self.connect(&device);
        }
        let passkey = passkey(&self.name, &device, self.now_s);
        self.stage = LinkStage::Asking { device, passkey };
        Ok(())
    }

    fn answered(&mut self, same: bool) -> Result<(), Refusal> {
        let LinkStage::Asking { device, .. } = &self.stage else {
            return Err(Refusal::NoSuchItem);
        };
        let name = device.clone();
        self.stage = LinkStage::Idle;
        if !same {
            return Ok(());
        }
        if self.paired.len() >= PAIRED {
            let mut paired = self.paired.iter();
            // The one paired longest ago gives way, but not while it is in use.
            let oldest = paired.position(|known| known.link != DeviceLink::Connected);
            if let Some(oldest) = oldest {
                self.paired.remove(oldest);
            }
        }
        self.found.retain(|found| *found != name);
        let link = if self.connected() < CONNECTED {
            DeviceLink::Connected
        } else {
            DeviceLink::Apart
        };
        self.paired.push(PairedDevice {
            name,
            reconnects: true,
            link,
        });
        Ok(())
    }

    fn connect(&mut self, device: &str) -> Result<(), Refusal> {
        let connected = self.known(device)?.link == DeviceLink::Connected;
        self.need_near(device)?;
        if !connected && self.connected() >= CONNECTED {
            return Err(LinkRefusal::Full.into());
        }
        self.known(device)?.link = DeviceLink::Connected;
        Ok(())
    }
}

/// The key that both devices show, another one every time.
fn passkey(display: &str, device: &str, now_s: f64) -> u32 {
    let names = display.bytes().chain(device.bytes());
    let bytes = names.chain(now_s.to_bits().to_le_bytes());
    let mixed = bytes.fold(0x811c_9dc5_u32, |mixed, byte| {
        (mixed ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    mixed % 1_000_000
}

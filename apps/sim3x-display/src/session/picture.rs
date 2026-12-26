//! A picture of the screen for the card of a unit on another computer.

use std::cell::Cell;
use std::time::{Duration, Instant};

use sim3x_panel::{Panel, asked_picture_blocking, parts};
use tracing::warn;

use super::Link;

/// How long a picture may take to its card. The crew is told nothing after that, and can ask
/// for another.
const PATIENCE: Duration = Duration::from_secs(10);

/// What was sent, and how many pictures the card had before.
#[derive(Default)]
pub(super) struct Sent(Cell<Option<(u32, Instant)>>);

impl Sent {
    /// Sends a picture of `panel` over the `link` if the crew asked for one, and has the display
    /// say so once there are more on the card than before. Now there are `kept`.
    pub(super) fn go_on_blocking(
        &self,
        kept: u32,
        link: &Link,
        panel: &mut Panel,
        gpu: (&wgpu::Device, &wgpu::Queue),
    ) {
        if self.has_arrived(kept) {
            panel.screenshot_saved();
        }
        let Some(png) = asked_picture_blocking(panel, gpu) else {
            return;
        };
        self.send(kept, link, &png);
    }

    pub(super) fn send(&self, kept: u32, link: &Link, png: &[u8]) {
        for part in parts(png) {
            if let Err(error) = link.send(&part) {
                warn!(%error, "a picture of the screen is lost");
                return;
            }
        }
        self.0.set(Some((kept, Instant::now())));
    }

    /// Whether the picture that was sent is on the card, once.
    pub(super) fn has_arrived(&self, kept: u32) -> bool {
        let Some((before, sent)) = self.0.get() else {
            return false;
        };
        let arrived = kept != before;
        let late = sent.elapsed() > PATIENCE;
        if late && !arrived {
            warn!("the simulator's computer has not kept the picture of the screen");
        }
        if arrived || late {
            self.0.set(None);
        }
        arrived
    }
}

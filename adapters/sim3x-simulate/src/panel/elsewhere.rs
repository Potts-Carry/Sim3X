//! The panel on other devices of the network, such as a tablet beside the simulator.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use sim3x_navdata::{Parts, Sim3xNavDb};
use sim3x_panel::PanelLink;
use tracing::{info, warn};

use crate::flight_deck::FlightDeck;

/// Shows the panel of the aircraft flown to every device that asks, while it has one.
pub(super) struct Elsewhere {
    /// Where to listen; nowhere when there is none, or when that failed.
    address: Option<SocketAddr>,
    link: Option<PanelLink>,
    /// What the avionics looked things up in when the devices were last shown them.
    database: Option<Arc<Sim3xNavDb>>,
}

impl Elsewhere {
    pub(super) const fn new(address: Option<SocketAddr>) -> Self {
        Self {
            address,
            link: None,
            database: None,
        }
    }

    /// Whether a device shows the panel.
    pub(super) fn has_stations(&self) -> bool {
        self.link.as_ref().is_some_and(PanelLink::has_stations)
    }

    /// Shows the avionics of `deck` as they are, and has them do what the crews at the
    /// other devices ask. The devices are offered the navigation data in the directories that
    /// `data` gives, and the charts that are drawn here. With other navigation data in use
    /// they are let go, and read what is offered when they come back.
    pub(super) fn step(&mut self, deck: &mut FlightDeck, data: impl Fn() -> Vec<PathBuf>) {
        if self.link.is_none()
            && let Some(address) = self.address
        {
            match PanelLink::listen(address, "Simulate", &files(&data(), deck.shared_database())) {
                Ok(link) => {
                    info!(address = %link.address(), "the panel can be shown with sim3x-display");
                    self.link = Some(link);
                }
                Err(error) => {
                    warn!(%error, "the panel cannot be shown with sim3x-display");
                    self.address = None;
                }
            }
        }
        if let Some(link) = &mut self.link {
            let shown = self.database.replace(Arc::clone(deck.shared_database()));
            if shown.is_some_and(|shown| !Arc::ptr_eq(&shown, deck.shared_database())) {
                link.restart(&files(&data(), deck.shared_database()));
            }
            link.hear(|action| deck.work(action));
            link.keep_pictures(|png| {
                let kept = deck
                    .aboard
                    .with_storage(|storage| storage.keep_picture_blocking(png));
                kept.unwrap_or_default()
            });
            // The avionics go on once a frame.
            link.frame(Instant::now());
            link.show(deck.suite(), deck.database());
        }
    }

    /// Leaves the network, as no such aircraft is flown.
    pub(super) fn leave(&mut self) {
        self.link = None;
        self.database = None;
    }

    /// Where it listens now.
    #[cfg(test)]
    pub(crate) fn address(&self) -> Option<SocketAddr> {
        self.link.as_ref().map(PanelLink::address)
    }
}

/// The files the devices draw the panel's maps, charts and pages from.
pub(crate) fn files(data: &[PathBuf], database: &Sim3xNavDb) -> Vec<PathBuf> {
    let mut files = Parts::files(data);
    files.extend_from_slice(database.chart_files());
    files
}

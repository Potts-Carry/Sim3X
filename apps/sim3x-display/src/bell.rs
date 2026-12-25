//! Something to wait for that several threads can ring.

use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Instant;

/// A bell. Each of its clones rings the same one.
#[derive(Debug, Clone, Default)]
pub(crate) struct Bell(Arc<(Mutex<bool>, Condvar)>);

impl Bell {
    /// Wakes whoever waits, or whoever waits next if nobody does now.
    pub(crate) fn ring(&self) {
        let (rung, waiting) = &*self.0;
        *rung.lock().unwrap_or_else(PoisonError::into_inner) = true;
        waiting.notify_one();
    }

    /// Waits until it has been rung since this was last called, or until `end`.
    pub(crate) fn wait_until_blocking(&self, end: Instant) {
        let (rung, waiting) = &*self.0;
        let rung = rung.lock().unwrap_or_else(PoisonError::into_inner);
        let patience = end.saturating_duration_since(Instant::now());
        let (mut rung, _) = waiting
            .wait_timeout_while(rung, patience, |rung| !*rung)
            .unwrap_or_else(PoisonError::into_inner);
        *rung = false;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const LONG: Duration = Duration::from_secs(60);

    #[test]
    fn it_wakes_who_waits_and_who_comes_too_late() {
        let bell = Bell::default();
        let began = Instant::now();
        bell.ring();
        bell.ring();
        bell.wait_until_blocking(began + LONG);
        // It was rung twice before anybody waited, which is one thing to look for.
        bell.wait_until_blocking(Instant::now() + Duration::from_millis(5));
        let other = bell.clone();
        std::thread::scope(|scope| {
            scope.spawn(move || other.ring());
            bell.wait_until_blocking(began + LONG);
        });
        assert!(began.elapsed() < LONG);
    }
}

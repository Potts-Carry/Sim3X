//! The key of the simulator's own autopilot, while no display shows the panel.

use sim3x_panel::PanelLink;

use super::*;

const MASTER: &str = "AUTOPILOT MASTER";

impl Together {
    fn press_own_key(&mut self) {
        self.msfs.variables.insert(MASTER.to_owned(), 1.0);
    }

    fn turned_off(&self) -> usize {
        let keys = self.msfs.keys.iter();
        keys.filter(|(name, _)| name == "AUTOPILOT_OFF").count()
    }
}

#[test]
fn the_key_takes_ours_off_and_then_belongs_to_the_simulator() {
    let mut together = Together::with_the_autopilot();
    // The device goes on listening to somebody else.
    let other = PanelLink::listen("127.0.0.1:0".parse().unwrap(), "another", &[]).unwrap();
    together.station = calling(other.address());
    let began = Instant::now();
    let mut presses = 0;
    // The host learns some time later that the display has left. Before that only the
    // simulator's autopilot is turned off, as ever.
    while together.host.suite().afcs.engaged {
        assert!(began.elapsed() < PATIENCE, "ours cannot be switched off");
        together.press_own_key();
        presses += 1;
        together.fly(0.2);
        together.attend_until(|msfs| msfs.variables[MASTER] == 0.0);
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(together.turned_off(), presses, "once for every press");
    assert!(together.host.suite().afcs.disconnect.is_some(), "it alerts");
    together.attend_until(|msfs| msfs.variables["AILERON POSITION"] == 0.0);

    let set = together.msfs.set;
    together.press_own_key();
    together.fly(2.0);
    assert_eq!(together.is(MASTER), 1.0, "it is the simulator's now");
    assert_eq!((together.turned_off(), together.msfs.set), (presses, set));
}

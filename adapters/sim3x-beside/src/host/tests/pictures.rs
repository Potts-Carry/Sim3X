//! A picture of the screen that is taken at a device beside the simulator.

use sim3x_panel::parts;

use super::*;

/// A picture of a single black pixel.
const PNG: [u8; 70] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 96, 96, 96, 248, 15, 0, 1,
    4, 1, 0, 95, 229, 195, 75, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

#[test]
fn it_is_on_the_card_of_the_unit_and_its_crew_is_told() {
    let mut bench = Bench::new();
    let address = bench.host.panel_address();
    let device: Station<Received, CrewAction> =
        Station::connect_blocking(address, PROTOCOL, AT_LAST).unwrap();
    for part in parts(&PNG) {
        device.send(&part).unwrap();
    }
    let began = Instant::now();
    let mut kept = 0;
    while kept == 0 {
        assert!(began.elapsed() < AT_LAST, "nobody was told");
        bench.fly(0.04);
        if let Some(shown) = device.latest_blocking(FRAME) {
            kept = shown.pictures;
        }
    }
    let card = bench.folder.path().join("unit/card/screenshots");
    let saved = std::fs::read(card.join("screenshot-0001.png")).unwrap();
    assert_eq!((kept, saved.as_slice()), (1, PNG.as_slice()));
}

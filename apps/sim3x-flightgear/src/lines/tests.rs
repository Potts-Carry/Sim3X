//! What the socket is not to be troubled by.

use sim3x_flightgear::Controls;

use super::*;

const LET_GO: Moved = Moved::All(Controls {
    aileron: 0.0,
    elevator: 0.0,
    aileron_trim: 0.0,
    trim: 0.0,
});

#[test]
fn nobody_there_is_no_reason_to_stop() {
    let own = "127.0.0.1:0".parse().unwrap();
    let mut lines = Lines::bind(&Arguments {
        records: own,
        servos_port: 9,
        settings_port: 9,
        ..Arguments::default()
    })
    .unwrap();
    lines.send_controls(&LET_GO);
    lines.from = Some(SocketAddr::new(lines.address().ip(), 9));
    for _ in 0..3 {
        lines.send_controls(&LET_GO);
        assert!(matches!(
            lines.next_blocking(Instant::now(), false).unwrap(),
            Heard::Nothing
        ));
    }
}

#[test]
fn a_port_in_use_is_named() {
    let taken = UdpSocket::bind("127.0.0.1:0").unwrap();
    let arguments = Arguments {
        records: taken.local_addr().unwrap(),
        ..Arguments::default()
    };
    let refused = Lines::bind(&arguments).unwrap_err().to_string();
    let port = arguments.records.port().to_string();
    assert!(refused.contains(&port), "{refused}");
}

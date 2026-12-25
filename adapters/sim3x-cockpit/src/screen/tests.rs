use std::net::{Ipv4Addr, TcpListener};

use super::*;

/// The simulator waits for a screen that ends: it must not wait for the next call as well.
#[test]
fn a_screen_that_is_told_to_end_does_not_call_again() {
    let program = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = program.local_addr().unwrap();
    let (say, orders) = channel();
    say.send(Order::Stop).unwrap();
    std::thread::scope(|scope| {
        // It hangs up at once, so that the screen would call again after a while.
        scope.spawn(|| drop(program.accept().unwrap()));
        run(address, [64, 48], &Shared::default(), &orders);
    });
    program.set_nonblocking(true).unwrap();
    assert!(program.accept().is_err(), "it called again");
}

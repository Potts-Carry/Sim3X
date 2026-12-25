//! Both ends on a socket of this computer.

use std::io::Write;
use std::net::Ipv4Addr;

use super::*;
use crate::{Control, Glass, Phase, Picture, Screen, Worked};

const SIZE: [u32; 2] = [64, 48];
const PATIENCE: Duration = Duration::from_secs(10);

fn server() -> Server {
    Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap()
}

fn rgba(shade: u8) -> Vec<u8> {
    vec![shade; 64 * 48 * 4]
}

/// Works until `done` finds something.
fn until<T>(what: &str, mut done: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + PATIENCE;
    while Instant::now() < end {
        if let Some(found) = done() {
            return found;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("{what} did not happen");
}

fn linked() -> (Server, Screen) {
    let server = server();
    let screen = Screen::open(server.address(), SIZE).unwrap();
    until("the link", || {
        server.wanted().filter(|_| screen.is_linked())
    });
    (server, screen)
}

/// Shows `shade` until the screen has it.
fn shown(server: &mut Server, screen: &Screen, shade: u8) -> Picture {
    until("the picture", || {
        server.show(Some(&rgba(shade)));
        match screen.look() {
            Glass::New(picture) if picture.rgba().first() == Some(&shade) => Some(picture),
            _ => None,
        }
    })
}

#[test]
fn the_picture_arrives_and_goes() {
    let (mut server, screen) = linked();
    assert_eq!(server.wanted(), Some(SIZE));
    assert_eq!(screen.look(), Glass::Dark);
    let picture = shown(&mut server, &screen, 7);
    assert_eq!((picture.size(), picture.rgba()), (SIZE, &*rgba(7)));
    screen.give_back(picture);
    shown(&mut server, &screen, 8);
    until("the dark", || {
        server.show(None);
        (screen.look() == Glass::Dark).then_some(())
    });
    // The same picture as before is sent again, for the screen has forgotten it.
    shown(&mut server, &screen, 8);
}

#[test]
fn an_unchanged_picture_stays_as_long_as_the_panel_vouches_for_it() {
    let (mut server, screen) = linked();
    shown(&mut server, &screen, 5);
    let end = Instant::now() + crate::STALE + Duration::from_millis(500);
    while Instant::now() < end {
        server.show(Some(&rgba(5)));
        assert_eq!(screen.look(), Glass::Same);
        std::thread::sleep(Duration::from_millis(20));
    }
    // The program hangs: the link is there, and nobody vouches any more.
    until("the dark", || (screen.look() == Glass::Dark).then_some(()));
    assert!(screen.is_linked());
}

#[test]
fn what_the_crew_does_arrives_in_its_order() {
    let (server, screen) = linked();
    let touch = |phase| Said::Touch {
        phase,
        at: [3.5, 4.5],
    };
    let done = [
        touch(Phase::Down),
        touch(Phase::Up),
        Said::Control(Control::RightInner, Worked::Turned(2)),
    ];
    done.iter().for_each(|said| screen.say(*said));
    let mut heard = Vec::new();
    until("the hands", || {
        heard.extend(server.heard());
        (heard.len() == done.len()).then_some(())
    });
    assert_eq!(heard, done.map(Heard::Said));
    drop(screen);
    until("the farewell", || {
        server.heard().contains(&Heard::Left).then_some(())
    });
    until("the empty cockpit", || {
        server.wanted().is_none().then_some(())
    });
}

#[test]
fn a_bell_rings_when_the_crew_does_something() {
    let (ring, rung) = std::sync::mpsc::channel();
    let address = (Ipv4Addr::LOCALHOST, 0).into();
    let server = Server::listen(address, move || {
        ring.send(()).ok();
    });
    let server = server.unwrap();
    let screen = Screen::open(server.address(), SIZE).unwrap();
    until("the link", || {
        server.wanted().filter(|_| screen.is_linked())
    });
    let said = Said::Control(Control::Menu, Worked::Pressed);
    screen.say(said);
    rung.recv_timeout(PATIENCE).unwrap();
    assert_eq!(server.heard(), [Heard::Said(said)]);
}

#[test]
fn the_screen_goes_dark_with_the_program_and_finds_it_again() {
    let (mut server, screen) = linked();
    let address = server.address();
    shown(&mut server, &screen, 1);
    drop(server);
    until("the dark", || (screen.look() == Glass::Dark).then_some(()));
    until("the news", || screen.take_news());
    screen.say(Said::Control(Control::Menu, Worked::Pressed));
    let mut server = until("the port", || Server::listen(address, || {}).ok());
    until("the link", || {
        server.wanted().filter(|_| screen.is_linked())
    });
    shown(&mut server, &screen, 2);
    // What was done while nobody was there is not done now.
    assert!(server.heard().is_empty());
}

#[test]
fn a_screen_without_a_program_ends_soon() {
    let address = server().address();
    let screen = Screen::open(address, SIZE).unwrap();
    until("the news", || screen.take_news());
    let began = Instant::now();
    drop(screen);
    assert!(began.elapsed() < Duration::from_secs(2));
}

#[test]
fn a_stranger_is_not_shown_anything() {
    let (mut server, screen) = linked();
    let mut stranger = TcpStream::connect(server.address()).unwrap();
    stranger.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    shown(&mut server, &screen, 9);
    assert!(screen.is_linked());
}

#[test]
fn a_picture_of_another_size_is_not_sent() {
    let (mut server, screen) = linked();
    server.show(Some(&[0; 16]));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(screen.look(), Glass::Dark);
}

#[test]
fn other_computers_cannot_reach_it() {
    let everywhere = (Ipv4Addr::UNSPECIFIED, 0).into();
    let refused = Server::listen(everywhere, || {});
    assert!(matches!(refused, Err(CockpitError::NotLocal(_))));
}

//! Several calls for the one place.

use super::*;

const ORIGIN: &str = "Origin: coui://html_ui\r\n";
/// The last word to a page whose place another has, as it is on the line.
const REPLACED: &[u8] = b"\x0F\xA0replaced";

fn hello() -> Vec<u8> {
    let mut hello = Vec::new();
    wire::greet(&mut hello, SIZE).unwrap();
    hello
}

/// Has a page that has called ask to be let in, and greet.
fn greet(page: &mut TcpStream) {
    page.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    page.write_all(asks(ORIGIN).as_bytes()).unwrap();
    let mut answer = Vec::new();
    while !answer.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        page.read_exact(&mut byte).unwrap();
        answer.extend(byte);
    }
    say(page, BINARY, &hello());
    assert_eq!(hear(page), (0x82, hello()));
}

/// Shows a picture until `page` has it.
fn has_the_place(server: &mut Server, page: &mut TcpStream) {
    let end = Instant::now() + Duration::from_secs(10);
    page.set_read_timeout(Some(Duration::from_millis(100)))
        .unwrap();
    let shown = [7, 7, 7, 255].repeat(200 * 100);
    while page.peek(&mut [0]).is_err() {
        assert!(Instant::now() < end, "it is not shown to");
        server.show(Some(&shown));
    }
    page.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    assert_eq!(picture(page), shown);
}

#[test]
fn the_latest_call_has_the_place_whichever_is_attended_to_first() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    let mut calls = [(); 3].map(|()| TcpStream::connect(server.address()).unwrap());
    let [first, second, last] = &mut calls;
    greet(last);
    has_the_place(&mut server, last);
    for late in [second, first] {
        greet(late);
        assert_eq!(hear(late), (0x88, REPLACED.to_vec()));
    }
    // Neither of them has taken anything away.
    let here = {
        let mut here = Vec::new();
        wire::write_told(&mut here, Told::Here).unwrap();
        here
    };
    say(last, BINARY, &here);
    server.show(Some(&[8, 8, 8, 255].repeat(200 * 100)));
    let (kind, _) = hear(last);
    assert_eq!(kind, 0x82);
    assert!(server.heard().is_empty(), "nobody has left");
}

#[test]
fn a_page_that_was_replaced_is_told_so_and_works_nothing_more() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    let mut before = TcpStream::connect(server.address()).unwrap();
    greet(&mut before);
    has_the_place(&mut server, &mut before);
    let mut after = TcpStream::connect(server.address()).unwrap();
    greet(&mut after);
    has_the_place(&mut server, &mut after);
    let word = std::iter::repeat_with(|| hear(&mut before)).find(|(kind, _)| *kind == 0x88);
    assert_eq!(word, Some((0x88, REPLACED.to_vec())));

    let touch = |phase| {
        Told::Said(Said::Touch {
            phase,
            at: [1.0; 2],
        })
    };
    let say_touch = |page: &mut TcpStream, phase| {
        let mut said = Vec::new();
        wire::write_told(&mut said, touch(phase)).unwrap();
        say(page, BINARY, &said);
    };
    say_touch(&mut before, Phase::Down);
    say(&mut before, 8, &[]);
    // The server has read all of it once it ends the link.
    assert_eq!(before.read(&mut [0]).unwrap(), 0);
    say_touch(&mut after, Phase::Up);
    let end = Instant::now() + Duration::from_secs(10);
    let mut heard = Vec::new();
    while heard.len() < 2 {
        assert!(Instant::now() < end, "only {heard:?}");
        heard.extend(server.heard().into_iter().map(|(_, heard)| heard));
    }
    let Told::Said(up) = touch(Phase::Up) else {
        panic!("no touch");
    };
    assert_eq!(heard, [Heard::Left, Heard::Said(up)]);
    assert_eq!(server.wanted(), Some(SIZE));
}

#[test]
fn calls_that_nobody_holds_any_more_do_not_keep_the_living_one_out() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    for _ in 0..3 {
        // A page that was loaded anew before it was let in.
        let mut dead = TcpStream::connect(server.address()).unwrap();
        dead.write_all(asks(ORIGIN).as_bytes()).unwrap();
        say(&mut dead, BINARY, &hello());
    }
    let mut living = TcpStream::connect(server.address()).unwrap();
    greet(&mut living);
    has_the_place(&mut server, &mut living);
}

/// The page knows the word by its reason, which no compiler compares with this.
#[test]
fn the_page_knows_the_word_that_it_was_replaced() {
    let script =
        include_str!("../../../../../../apps/sim3x-msfs-cockpit/package/html_ui/Sim3X/cockpit.js");
    let reason = String::from_utf8(REPLACED[2..].to_vec()).unwrap();
    assert!(script.contains(&format!("const REPLACED = \"{reason}\";")));
}

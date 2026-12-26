//! A page as a browser would have it, on a socket of this computer.

mod calls;
mod whole;

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use super::super::{Heard, Server};
use super::{BINARY, Page, accepted};
use crate::wire::{self, Told};
use crate::{Phase, Said};

const SIZE: [u32; 2] = [200, 100];

fn asks(origin: &str) -> String {
    format!(
        "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nupgrade: WebSocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Version: 13\r\n{origin}Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
    )
}

fn call(server: &Server, origin: &str) -> (TcpStream, String) {
    let mut page = TcpStream::connect(server.address()).unwrap();
    page.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    page.write_all(asks(origin).as_bytes()).unwrap();
    let mut answer = Vec::new();
    while !answer.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        page.read_exact(&mut byte).unwrap();
        answer.extend(byte);
    }
    (page, String::from_utf8(answer).unwrap())
}

/// Says `body` as a page does, masked.
fn say(page: &mut TcpStream, kind: u8, body: &[u8]) {
    let mask = [1, 2, 3, 4];
    page.write_all(&[0x80 | kind, 0x80 | body.len() as u8])
        .unwrap();
    page.write_all(&mask).unwrap();
    let masked = body.iter().zip(mask.iter().cycle()).map(|(a, b)| a ^ b);
    page.write_all(&masked.collect::<Vec<_>>()).unwrap();
}

/// The next message, and its kind.
fn hear(page: &mut TcpStream) -> (u8, Vec<u8>) {
    let mut head = [0; 2];
    page.read_exact(&mut head).unwrap();
    let length = match head[1] {
        126 => {
            let mut more = [0; 2];
            page.read_exact(&mut more).unwrap();
            usize::from(u16::from_be_bytes(more))
        }
        127 => {
            let mut more = [0; 8];
            page.read_exact(&mut more).unwrap();
            u64::from_be_bytes(more) as usize
        }
        short => usize::from(short),
    };
    let mut body = vec![0; length];
    page.read_exact(&mut body).unwrap();
    (head[0], body)
}

/// The pixels of the next picture, which the page is sent as a whole in one part.
fn picture(page: &mut TcpStream) -> Vec<u8> {
    assert_eq!(hear(page), (0x82, vec![8, 1, 0]));
    let (kind, part) = hear(page);
    assert_eq!((kind, &part[..4]), (0x82, &[0; 4][..]));
    let format = image::ImageFormat::Png;
    let part = image::load_from_memory_with_format(&part[4..], format).unwrap();
    let rgba = part.into_rgba8();
    assert_eq!(rgba.dimensions(), (SIZE[0], SIZE[1]));
    rgba.into_raw()
}

#[test]
fn only_a_page_of_the_simulator_is_let_in() {
    // Key and answer are those of the example in RFC 6455.
    let let_in = accepted(&asks("Origin: coui://html_ui\r\n"));
    assert_eq!(let_in.as_deref(), Some("s3pPLMBiTxaQ9kYGzzhZRbK+xOo="));
    for origin in [
        "",
        "Origin: null\r\n",
        "Origin: https://example.com\r\n",
        "Origin: http://127.0.0.1\r\n",
        "Origin: https://coui://html_ui\r\n",
        "Origin: coui://html_ui\r\nOrigin: https://example.com\r\n",
    ] {
        assert_eq!(accepted(&asks(origin)), None, "{origin}");
    }
    let server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    let (_, answer) = call(&server, "Origin: https://example.com\r\n");
    assert!(answer.starts_with("HTTP/1.1 403 "), "{answer}");
    assert_eq!(server.wanted(), None);
}

#[test]
fn a_page_sees_the_picture_and_works_the_panel() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    let (mut page, answer) = call(&server, "Origin: coui://html_ui\r\n");
    assert!(answer.starts_with("HTTP/1.1 101 "), "{answer}");
    let mut hello = Vec::new();
    wire::greet(&mut hello, SIZE).unwrap();
    say(&mut page, 2, &hello);
    assert_eq!(hear(&mut page), (0x82, hello));
    let end = Instant::now() + Duration::from_secs(10);
    while server.wanted() != Some(SIZE) {
        assert!(Instant::now() < end, "it is not shown to");
    }

    let rgba: Vec<u8> = (0..200 * 100_u32)
        .flat_map(|at| [at as u8, (at >> 8) as u8, 7, 255])
        .collect();
    server.show(Some(&rgba));
    assert_eq!(picture(&mut page), rgba);

    say(&mut page, 9, b"there?");
    assert_eq!(hear(&mut page), (0x8A, b"there?".to_vec()));
    let touch = Said::Touch {
        phase: Phase::Down,
        at: [12.5, 40.0],
    };
    let mut said = Vec::new();
    wire::write_told(&mut said, Told::Said(touch)).unwrap();
    // In two messages, which a page may do.
    say(&mut page, 2, &said[..5]);
    say(&mut page, 2, &said[5..]);
    say(&mut page, 8, &[]);
    let mut heard = Vec::new();
    while heard.len() < 2 {
        assert!(Instant::now() < end, "only {heard:?}");
        heard.extend(server.heard().into_iter().map(|(_, heard)| heard));
    }
    assert_eq!(heard, [Heard::Said(touch), Heard::Left]);
}

#[test]
fn a_page_that_draws_slowly_gets_the_newest_picture_next() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    let (mut page, _) = call(&server, "Origin: coui://html_ui\r\n");
    let mut hello = Vec::new();
    wire::greet(&mut hello, SIZE).unwrap();
    say(&mut page, 2, &hello);
    hear(&mut page);
    let end = Instant::now() + Duration::from_secs(10);
    while server.wanted().is_none() {
        assert!(Instant::now() < end, "it is not shown to");
    }
    let shade = |shade| [shade, shade, shade, 255].repeat(200 * 100);
    // It unpacks three at once, and no more are on their way.
    for early in 1..=3 {
        server.show(Some(&shade(early)));
        assert_eq!(picture(&mut page).first(), Some(&early));
    }
    for later in 4..8 {
        server.show(Some(&shade(later)));
    }
    page.set_read_timeout(Some(Duration::from_millis(200)))
        .unwrap();
    assert!(page.read_exact(&mut [0]).is_err(), "it has not drawn yet");
    page.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut here = Vec::new();
    wire::write_told(&mut here, Told::Here).unwrap();
    say(&mut page, 2, &here);
    assert_eq!(picture(&mut page).first(), Some(&7));
}

#[test]
fn a_long_message_stays_one() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let mut far = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    far.write_all(asks("Origin: coui://html_ui\r\n").as_bytes())
        .unwrap();
    let page = Page::answer(listener.accept().unwrap().0).unwrap();
    let mut answer = Vec::new();
    while !answer.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        far.read_exact(&mut byte).unwrap();
        answer.extend(byte);
    }
    // The socket takes it in several pieces, the last not a full one.
    let long: Vec<u8> = (0..150_000).map(|at| (at % 251) as u8).collect();
    std::thread::scope(|threads| {
        threads.spawn(|| page.send(BINARY, &long).unwrap());
        assert_eq!(hear(&mut far), (0x82, long.clone()));
    });
}

/// The page greets with bytes of its own, which no compiler compares with these.
#[test]
fn the_page_greets_as_the_panel_does() {
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/sim3x-msfs-cockpit/package/html_ui/Sim3X/cockpit.js"
    );
    let script = std::fs::read_to_string(script).unwrap();
    let (_, greeting) = script.split_once("const GREETING = [").unwrap();
    let (greeting, _) = greeting.split_once(']').unwrap();
    let greeting: Vec<u8> = greeting
        .split(',')
        .map(|byte| {
            let byte = byte.trim();
            byte.strip_prefix("0x").map_or_else(
                || byte.parse().unwrap(),
                |hex| u8::from_str_radix(hex, 16).unwrap(),
            )
        })
        .collect();
    let mut hello = Vec::new();
    wire::greet(&mut hello, SIZE).unwrap();
    // The size of the picture follows.
    assert_eq!(greeting, hello[..hello.len() - 4]);
}

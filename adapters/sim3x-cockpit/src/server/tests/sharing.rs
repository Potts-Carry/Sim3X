//! Textures are agreed on and passed to and fro. The numbers stand for no real ones.

use super::*;
use crate::{Came, Texture};

const DEVICE: [u8; 16] = [7; 16];

fn offer() -> Offer {
    let texture = |number| Texture {
        bytes: 3 << 20,
        memory: number,
        semaphore: number + 100,
    };
    Offer {
        process: 4_711,
        textures: (1..=3).map(texture).collect(),
    }
}

fn ready(texture: u8, number: u64) -> Ready {
    Ready { texture, number }
}

/// What the cockpit has said, once `told` is content with it.
fn asked(server: &Server, told: impl Fn(&Sharing) -> bool) -> Sharing {
    until("the word", || server.sharing().filter(&told))
}

/// Everything that comes until there are `count` pictures.
fn pictures(screen: &Screen, count: usize) -> Vec<Ready> {
    let mut all = Vec::new();
    until("the pictures", || {
        all.extend(screen.came().ready);
        (all.len() >= count).then_some(())
    });
    all
}

/// Both ends with the offer taken, and which cockpit it is.
fn sharing() -> (Server, Screen, u32) {
    let (server, screen) = linked();
    screen.name_device(DEVICE);
    let cockpit = asked(&server, |sharing| sharing.device == Some(DEVICE)).cockpit;
    server.offer(cockpit, offer());
    let came = until("the offer", || screen.came().offer);
    assert_eq!(came, offer());
    screen.answer(true);
    asked(&server, |sharing| sharing.taken == Some(true));
    (server, screen, cockpit)
}

#[test]
fn finished_pictures_all_arrive_and_textures_come_back() {
    let (mut server, screen, cockpit) = sharing();
    assert_eq!(screen.look(), Glass::Dark);
    // The cockpit has to wait on each, so none may be left out for a newer one.
    let all = [ready(0, 1), ready(1, 2), ready(2, 3)];
    for ready in all {
        server.show_ready(cockpit, ready);
    }
    assert_eq!(pictures(&screen, 3), all);
    until("the vouching", || {
        (screen.look() == Glass::Same).then_some(())
    });
    screen.free(1);
    screen.free(0);
    let mut freed = Vec::new();
    until("the textures", || {
        freed.extend(server.sharing()?.freed);
        (freed == [1, 0]).then_some(())
    });
    assert_eq!(asked(&server, |_| true).freed, []);
    until("the dark", || {
        server.show(None);
        (screen.look() == Glass::Dark).then_some(())
    });
}

#[test]
fn a_texture_that_comes_back_rings_only_if_a_picture_waits_for_it() {
    let rung = Arc::new(Mutex::new(0));
    let ring = Arc::clone(&rung);
    let address = (Ipv4Addr::LOCALHOST, 0).into();
    let server = Server::listen(address, move || *locked(&ring) += 1).unwrap();
    let screen = Screen::open(server.address(), SIZE).unwrap();
    let cockpit = until("the cockpit", || server.sharing()).cockpit;
    server.offer(cockpit, offer());
    until("the offer", || screen.came().offer);
    screen.answer(true);
    asked(&server, |sharing| sharing.taken == Some(true));
    until("the bell", || (*locked(&rung) > 0).then_some(()));
    let before = *locked(&rung);
    let freed = |texture| {
        screen.free(texture);
        asked(&server, |sharing| sharing.freed == [texture]);
    };
    freed(0);
    freed(1);
    assert_eq!(*locked(&rung), before);
    server.await_texture(cockpit);
    freed(2);
    until("the bell", || (*locked(&rung) > before).then_some(()));
    freed(0);
    assert_eq!(*locked(&rung), before + 1);
    // One that came back before anybody waited is told of at once.
    screen.free(1);
    until("the bell", || {
        server.await_texture(cockpit);
        (*locked(&rung) > before + 1).then_some(())
    });
}

#[test]
fn a_shared_picture_grows_old_like_any_other() {
    let (mut server, screen, cockpit) = sharing();
    server.show_ready(cockpit, ready(0, 1));
    pictures(&screen, 1);
    until("the picture", || {
        (screen.look() == Glass::Same).then_some(())
    });
    std::thread::sleep(crate::STALE + Duration::from_millis(100));
    assert_eq!(screen.look(), Glass::Dark);
}

#[test]
fn pictures_through_main_memory_go_on_until_there_are_others_and_after_them() {
    let (mut server, screen) = linked();
    shown(&mut server, &screen, 3);
    screen.name_device(DEVICE);
    let cockpit = asked(&server, |sharing| sharing.device.is_some()).cockpit;
    server.offer(cockpit, offer());
    until("the offer", || screen.came().offer);
    screen.answer(false);
    asked(&server, |sharing| sharing.taken == Some(false));
    shown(&mut server, &screen, 4);
    server.show_ready(cockpit, ready(0, 1));
    pictures(&screen, 1);
    // It is the one sent last, but not the one that is there now.
    shown(&mut server, &screen, 4);
}

#[test]
fn a_new_link_begins_anew() {
    let (server, screen, cockpit) = sharing();
    let address = server.address();
    drop(server);
    let ended = until("the end", || Some(screen.came()).filter(|came| came.ended));
    assert_eq!((ended.offer, ended.ready), (None, Vec::new()));
    let mut server = until("the port", || Server::listen(address, || {}).ok());
    let sharing = asked(&server, |sharing| sharing.device == Some(DEVICE));
    assert_eq!(sharing.taken, None);
    // What is meant for another cockpit does not come to this one.
    let other = sharing.cockpit.wrapping_add(cockpit).wrapping_add(9);
    server.offer(other, offer());
    server.show_ready(other, ready(0, 1));
    shown(&mut server, &screen, 1);
    let came = screen.came();
    assert_eq!((came.offer, came.ready), (None, Vec::new()));
}

#[test]
fn a_picture_in_no_texture_that_was_offered_ends_the_link() {
    let (mut server, screen, cockpit) = sharing();
    assert_eq!(screen.came(), Came::default());
    server.show_ready(cockpit, ready(3, 1));
    until("the end", || Some(screen.came()).filter(|came| came.ended));
    let news = until("the news", || screen.take_news());
    assert!(matches!(news, CockpitError::Foreign(_)), "{news}");
}

#[test]
fn a_device_named_before_the_program_answers_is_told_after_it() {
    let program = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let screen = Screen::open(program.local_addr().unwrap(), SIZE).unwrap();
    let (mut call, _) = program.accept().unwrap();
    assert_eq!(wire::greeted(&mut call).unwrap(), SIZE);
    screen.name_device(DEVICE);
    // The screen looks for orders twice a second meanwhile.
    std::thread::sleep(Duration::from_millis(700));
    wire::greet(&mut call, SIZE).unwrap();
    let told = std::iter::repeat_with(|| wire::read_told(&mut call).unwrap());
    let mut told = told.take(5);
    assert!(told.any(|told| matches!(told, Told::Device(DEVICE))));
}

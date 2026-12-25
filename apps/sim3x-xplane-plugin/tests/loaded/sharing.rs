//! Textures that the panel's program shares with the plugin.

use std::ffi::{c_int, c_void};
use std::os::windows::io::AsRawHandle;
use std::time::{Duration, Instant};

use sim3x_cockpit::{Offer, Ready, STALE, Server, Sharing, Texture};

use super::{PIXELS, XPlane, until};

/// One of the right size that is not there.
const NONE: Texture = Texture {
    bytes: PIXELS as u64,
    memory: 0,
    semaphore: 0,
};

fn offer(textures: [Texture; 3]) -> Offer {
    Offer {
        process: std::process::id(),
        textures: textures.to_vec(),
    }
}

const fn ready(texture: u8, number: u64) -> Ready {
    Ready { texture, number }
}

/// What the plugin tells about sharing, with a frame drawn between two looks.
fn asked(xplane: &XPlane, server: &Server, told: impl Fn(&Sharing) -> bool) -> Sharing {
    let mut found = None;
    until("the word about sharing", || {
        xplane.frame();
        found = server.sharing().filter(&told);
        found.is_some()
    });
    found.unwrap()
}

/// Pictures in textures of the panel's program. OpenGL is a stand-in, so this shows what it
/// is asked and in which order, not that a picture arrives.
pub(super) fn shared(xplane: &XPlane, mut server: Server, picture: &[u8]) {
    let cockpit = asked(xplane, &server, |sharing| sharing.device.is_some()).cockpit;
    // One that cannot be opened leaves the picture on its way through main memory.
    server.offer(cockpit, offer([NONE; 3]));
    asked(xplane, &server, |sharing| sharing.taken == Some(false));
    until("the picture through main memory", || {
        server.show(Some(picture));
        xplane.frame()
    });

    let file = tempfile::tempfile().unwrap();
    let handle = file.as_raw_handle().addr() as u64;
    let real = Texture {
        memory: handle,
        semaphore: handle,
        ..NONE
    };
    // Nor does OpenGL see one that is too small for the picture.
    xplane.events();
    let bytes = PIXELS as u64 - 1;
    server.offer(cockpit, offer([Texture { bytes, ..real }; 3]));
    asked(xplane, &server, |sharing| sharing.taken == Some(false));
    assert!(!xplane.events().contains("memory"));
    xplane.events();
    server.offer(cockpit, offer([real; 3]));
    asked(xplane, &server, |sharing| sharing.taken == Some(true));
    let opened = xplane.events();
    let one = format!("memory {PIXELS} true; semaphore true; storage 1 8058 1024 768 0; ");
    assert!(opened.contains(&one.repeat(3)), "{opened}");

    // The graphics processor is slow, so no texture comes back.
    xplane.shares(true, false);
    server.show_ready(cockpit, ready(0, 1));
    let mut seen = String::new();
    until("the first picture", || {
        assert!(xplane.frame());
        seen = xplane.events();
        seen.contains("wait")
    });
    let first = xplane.bound();
    assert_eq!(seen, format!("wait 0 1 {first} 9591; draw; "));
    server.show_ready(cockpit, ready(1, 2));
    until("the second picture", || {
        assert!(xplane.frame());
        seen = xplane.events();
        seen.contains("wait")
    });
    let second = xplane.bound();
    assert_ne!(second, first);
    assert_eq!(seen, format!("wait 0 1 {second} 9591; fence; draw; "));
    // Neither the one on the screen nor the one that is leaving can have a new picture.
    server.show_ready(cockpit, ready(1, 3));
    server.show_ready(cockpit, ready(0, 4));
    for _ in 0..20 {
        assert!(xplane.frame());
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(xplane.events(), "draw; ".repeat(20));
    assert_eq!(server.sharing().unwrap().freed, []);
    xplane.shares(true, true);
    let freed = asked(xplane, &server, |sharing| !sharing.freed.is_empty()).freed;
    assert_eq!(freed, [0]);
    assert!(xplane.events().starts_with("no fence; draw; "));

    pause(xplane, &mut server, (cockpit, second), picture);

    // The panel's program goes with a texture on the screen, and nothing of it stays.
    server.show(None);
    until("the dark", || !xplane.frame());
    // What was drawn while it waited does not matter.
    xplane.events();
    xplane.disable();
    assert_eq!(xplane.events(), "no semaphore; no memory; ".repeat(3));
    assert_eq!(xplane.left(), (0, 0), "{}", xplane.log());
    xplane.enable();
    ends(xplane, server, real, picture);
    xplane.disable();
}

/// X-Plane draws nothing for a while, with every texture in its hands. `second` is the number of
/// the one that is on the screen, which was the second to be shown.
fn pause(xplane: &XPlane, server: &mut Server, (cockpit, second): (u32, c_int), picture: &[u8]) {
    let long = STALE + Duration::from_millis(300);
    xplane.events();
    server.show_ready(cockpit, ready(0, 5));
    server.show_ready(cockpit, ready(2, 6));
    std::thread::sleep(long);
    // Both have to be waited on, and neither may be seen.
    assert!(!xplane.frame(), "an old picture is shown");
    let events = xplane.events();
    assert_eq!(events.matches("wait").count(), 2, "{events}");
    assert!(!events.contains("draw"), "{events}");
    assert_eq!(
        asked(xplane, server, |told| !told.freed.is_empty()).freed,
        [1, 0]
    );
    server.show_ready(cockpit, ready(1, 7));
    until("the new picture", || {
        let shown = xplane.frame();
        assert!(
            !shown || xplane.bound() == second,
            "an old picture is shown"
        );
        shown
    });
    assert_eq!(
        asked(xplane, server, |told| !told.freed.is_empty()).freed,
        [2]
    );

    // The panel sees that nothing comes back, and goes on through main memory.
    server.show_ready(cockpit, ready(0, 8));
    server.show_ready(cockpit, ready(2, 9));
    let end = Instant::now() + long;
    while Instant::now() < end {
        server.show(Some(picture));
        std::thread::sleep(Duration::from_millis(20));
    }
    xplane.events();
    assert!(xplane.frame(), "the first frame is without a picture");
    let events = xplane.events();
    let shared = events.split("wait 0 1 ").skip(1);
    let shared = shared.map(|rest| rest.split(' ').next().unwrap().parse::<c_int>().unwrap());
    let shared: Vec<_> = shared.chain([second]).collect();
    assert_eq!(shared.len(), 3, "{events}");
    assert!(!shared.contains(&xplane.bound()), "an old picture is shown");
}

/// How far the two ends have come when the panel's program goes.
#[derive(Debug, Clone, Copy)]
enum Step {
    Named,
    Offered,
    Refused,
    Taken,
    Drawn,
    Waiting,
}

/// The link ends at each step. The picture goes on through main memory with the next one, and no
/// handle is left open.
fn ends(xplane: &XPlane, server: Server, real: Texture, picture: &[u8]) {
    let address = server.address();
    let mut server = Some(server);
    let mut end_at = |step: Step| {
        let mut panel = server.take().unwrap();
        let cockpit = asked(xplane, &panel, |told| told.device.is_some()).cockpit;
        let answer = |panel: &Server, answer| {
            asked(xplane, panel, |told| told.taken == Some(answer));
        };
        match step {
            Step::Named => {}
            Step::Offered => {
                panel.offer(cockpit, offer([real; 3]));
                std::thread::sleep(Duration::from_millis(50));
            }
            Step::Refused => {
                // The first is open by the time that the last cannot be.
                panel.offer(cockpit, offer([real, real, NONE]));
                answer(&panel, false);
            }
            Step::Taken | Step::Drawn | Step::Waiting => {
                panel.offer(cockpit, offer([real; 3]));
                answer(&panel, true);
            }
        }
        if matches!(step, Step::Drawn | Step::Waiting) {
            panel.show_ready(cockpit, ready(0, 1));
            until("the shared picture", || xplane.frame());
        }
        if matches!(step, Step::Waiting) {
            panel.show_ready(cockpit, ready(1, 2));
            std::thread::sleep(Duration::from_millis(50));
        }
        drop(panel);
        until("the end", || !xplane.frame());
        let panel = server.insert(Server::listen(address, || {}).unwrap());
        until("the picture through main memory", || {
            panel.show(Some(picture));
            xplane.frame()
        });
    };
    let mut all = || {
        for step in [
            Step::Named,
            Step::Offered,
            Step::Refused,
            Step::Taken,
            Step::Drawn,
            Step::Waiting,
        ] {
            end_at(step);
        }
    };
    all();
    let before = open_handles();
    all();
    all();
    // Threads and sockets that just ended may still count. Ours would be 22 more in each round.
    until("the end of the handles", || open_handles() < before + 6);
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn GetProcessHandleCount(process: *mut c_void, count: *mut u32) -> c_int;
}

/// How many handles this process has, in which the plugin and the panel's program both are.
fn open_handles() -> u32 {
    let mut count = 0;
    assert_ne!(
        unsafe { GetProcessHandleCount(GetCurrentProcess(), &raw mut count) },
        0
    );
    count
}

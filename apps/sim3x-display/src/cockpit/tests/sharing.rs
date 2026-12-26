//! Textures that the panel's program lends to a cockpit. The screen here is told of them and
//! opens none; that another program finds the picture in them is shown where they are made.

use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// Works until `find` finds something.
fn found<T>(unit: &mut Unit, what: &str, mut find: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        unit.step_blocking().unwrap();
        if let Some(found) = find() {
            return found;
        }
        assert!(Instant::now() < end, "{what} did not come");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_cockpit_on_another_graphics_processor_has_pictures_through_main_memory() {
    let folder = tempfile::tempdir().unwrap();
    let mut unit = unit(folder.path());
    let screen = Screen::open(unit.server.address(), SIZE).unwrap();
    screen.name_device([0xEE; 16]);
    picture(&mut unit, &screen);
    // The start page stands still, so what follows is the word that it is still the present one.
    for _ in 0..50 {
        unit.step_blocking().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(unit.server.sharing().unwrap().device, Some([0xEE; 16]));
    assert_eq!(screen.look(), Glass::Same);
    assert_eq!(screen.came(), sim3x_cockpit::Came::default());
}

#[test]
fn a_cockpit_that_opens_textures_is_told_which_one_is_finished() {
    let folder = tempfile::tempdir().unwrap();
    let mut unit = unit(folder.path());
    // Only a graphics processor that can lend textures can show this.
    let Some(device) = unit.easel.lends() else {
        return;
    };
    let screen = Screen::open(unit.server.address(), SIZE).unwrap();
    screen.name_device(device);
    let offer = found(&mut unit, "the offer", || screen.came().offer);
    assert_eq!(offer.process, std::process::id());
    let least = u64::from(SIZE[0] * SIZE[1] * 4);
    assert!(offer.textures.iter().all(|texture| texture.bytes >= least));
    // Before the answer the picture goes on as it was.
    picture(&mut unit, &screen);
    screen.answer(true);
    let mut ready = Vec::new();
    found(&mut unit, "the shared pictures", || {
        ready.extend(screen.came().ready);
        (ready.len() == offer.textures.len()).then_some(())
    });
    let told = ready.iter().map(|ready| (ready.texture, ready.number));
    assert_eq!(told.collect::<Vec<_>>(), [(0, 1), (1, 2), (2, 3)]);
    // None comes back, as when the simulator does not draw. New pictures come all the same.
    picture(&mut unit, &screen);
    assert!(screen.came().ready.is_empty());
    // The next cockpit is offered others.
    drop(screen);
    let screen = Screen::open(unit.server.address(), SIZE).unwrap();
    screen.name_device(device);
    let next = found(&mut unit, "the next offer", || screen.came().offer);
    assert_eq!(next.textures.len(), offer.textures.len());
}

/// A unit whose screen has taken the textures that were offered, and all of them drawn into.
fn all_drawn(unit: &mut Unit) -> Option<Screen> {
    // Only a graphics processor that can lend textures can show this.
    let device = unit.easel.lends()?;
    let screen = Screen::open(unit.server.address(), SIZE).unwrap();
    screen.name_device(device);
    let offer = found(unit, "the offer", || screen.came().offer);
    screen.answer(true);
    let mut ready = 0;
    found(unit, "the shared pictures", || {
        ready += screen.came().ready.len();
        (ready == offer.textures.len()).then_some(())
    });
    Some(screen)
}

/// What wakes the panel is counted, and no time measured: a busy computer only takes longer.
#[test]
fn textures_that_come_back_do_not_make_the_panel_draw() {
    const NEWS: u32 = 10;
    const PICTURES: u32 = 60;
    /// Far longer than a texture takes to come back.
    const REST: Duration = Duration::from_millis(100);
    let folder = tempfile::tempdir().unwrap();
    let mut unit = unit(folder.path());
    let Some(screen) = all_drawn(&mut unit) else {
        return;
    };
    for texture in [0, 1, 2] {
        screen.free(texture);
    }
    let began = Instant::now();
    let is_over = || began.elapsed() > Duration::from_secs(120);
    let (bell, drawn) = (unit.bell.clone(), AtomicU32::new(0));
    let enough = || drawn.load(Ordering::SeqCst) >= PICTURES;
    let woken = std::thread::scope(|scope| {
        // The simulator draws at once whatever there is, and gives each texture back.
        scope.spawn(|| {
            while !enough() && !is_over() {
                for ready in screen.came().ready {
                    drawn.fetch_add(1, Ordering::SeqCst);
                    screen.free(ready.texture);
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        });
        scope.spawn(|| {
            for _ in 0..NEWS {
                bell.ring();
                std::thread::sleep(REST);
            }
        });
        let mut woken = 0;
        while !enough() && !is_over() {
            unit.step_blocking().unwrap();
            let end = Instant::now() + REST;
            unit.bell.wait_until_blocking(end);
            woken += u32::from(Instant::now() < end);
        }
        woken
    });
    assert!(enough(), "{drawn:?} drawn");
    // Each piece of news wakes it, and a texture only when all of them were away.
    assert!(woken <= 2 * NEWS, "woken {woken} times");
}

#[test]
fn a_picture_that_waits_for_a_texture_is_drawn_when_one_comes_back() {
    let folder = tempfile::tempdir().unwrap();
    let mut unit = unit(folder.path());
    let Some(screen) = all_drawn(&mut unit) else {
        return;
    };
    // This one finds no texture. What has rung until now is over.
    unit.step_blocking().unwrap();
    unit.bell.wait_until_blocking(Instant::now());
    assert!(screen.came().ready.is_empty());
    let freed = Instant::now();
    screen.free(1);
    unit.bell
        .wait_until_blocking(freed + Duration::from_secs(10));
    assert!(freed.elapsed() < Duration::from_secs(5), "the bell is mute");
    unit.step_blocking().unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    let mut ready = Vec::new();
    while ready.is_empty() && Instant::now() < end {
        ready = screen.came().ready;
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(ready.first().map(|ready| ready.texture), Some(1));
}

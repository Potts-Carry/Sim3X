//! X-Plane's weather, for a plugin that asks for it. The structure is written number by number,
//! by the offsets of X-Plane's SDK, and not with the plugin's own declaration.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::SeqCst};

use super::check;

/// The numbers of the structure in X-Plane 12.0, its size among them.
const NUMBERS: usize = 106;

/// 0: this X-Plane is too old to be asked. 1: it tells. 2: it knows nothing of any place.
static KIND: AtomicI32 = AtomicI32::new(1);
static ASKED: AtomicU32 = AtomicU32::new(0);
static IN_FRAME: AtomicBool = AtomicBool::new(false);
static ASKED_IN_FRAME: AtomicBool = AtomicBool::new(false);

/// Does the work of a frame, the only time at which the weather may be asked for.
pub(crate) fn in_frame(work: impl FnOnce()) {
    ASKED_IN_FRAME.store(false, SeqCst);
    IN_FRAME.store(true, SeqCst);
    work();
    IN_FRAME.store(false, SeqCst);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMFindSymbol(name: *const c_char) -> *mut c_void {
    let name = unsafe { CStr::from_ptr(name) };
    if name != c"XPLMGetWeatherAtLocation" || KIND.load(SeqCst) == 0 {
        return null_mut();
    }
    XPLMGetWeatherAtLocation as unsafe extern "C" fn(f64, f64, f64, *mut f32) -> c_int as *mut _
}

/// The air is the warmer the farther north, and the sky as written here.
#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMGetWeatherAtLocation(
    latitude: f64,
    _longitude: f64,
    altitude: f64,
    info: *mut f32,
) -> c_int {
    check(IN_FRAME.load(SeqCst) && !ASKED_IN_FRAME.swap(true, SeqCst));
    ASKED.fetch_add(1, SeqCst);
    let size = unsafe { info.cast::<c_int>().read() };
    check(size == 4 * NUMBERS as c_int);
    if KIND.load(SeqCst) == 2 {
        return 0;
    }
    let mut numbers = [0.0_f32; NUMBERS];
    // The winds begin at 16, six numbers each, and the clouds at 94, four each.
    let told = [
        (1, latitude as f32),
        (2, 5.0),
        (3, 99_000.0),
        (4, 0.25),
        (5, 250.0),
        (6, 9.0),
        (7, 0.5),
        (12, 7_000.0),
        (13, 0.75),
        (15, 101_000.0),
        (16, altitude as f32),
        (17, 9.0),
        (18, 250.0),
        (19, 14.0),
        (21, 0.5),
        (94, 2.0),
        (95, 0.5),
        (96, 2_000.0),
        (97, 1_000.0),
    ];
    for (place, number) in told {
        if let Some(value) = numbers.get_mut::<usize>(place) {
            *value = number;
        }
    }
    // The other layers of wind are not defined.
    for layer in 1..13 {
        if let Some(speed) = numbers.get_mut(17 + 6 * layer) {
            *speed = -1.0;
        }
    }
    let body = numbers.as_ptr();
    unsafe { std::ptr::copy_nonoverlapping(body.add(1), info.add(1), NUMBERS - 1) }
    1
}

/// Has X-Plane be of `kind`, and tells how often it was asked for the weather.
#[unsafe(no_mangle)]
extern "C" fn stand_in_weather(kind: c_int) -> u32 {
    KIND.store(kind, SeqCst);
    ASKED.load(SeqCst)
}

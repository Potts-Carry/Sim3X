//! X-Plane's own datarefs, and those the plugin offers.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::null_mut;

use crate::raw::{NotGiven, ReadNumber, ReadReal};
use crate::{check, world};

const PUBLISHED: *mut c_void = std::ptr::without_provenance_mut(0x53);

/// There is room for one.
#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMRegisterDataAccessor(
    name: *const c_char,
    kind: c_int,
    writable: c_int,
    read_number: ReadNumber,
    _: NotGiven,
    read_real: ReadReal,
    _: NotGiven,
    _: NotGiven,
    _: NotGiven,
    _: NotGiven,
    _: NotGiven,
    _: NotGiven,
    _: NotGiven,
    _: NotGiven,
    _: NotGiven,
    _: *mut c_void,
    _: *mut c_void,
) -> *mut c_void {
    // As a whole number and a real one, and nobody else can set it.
    check(kind == 1 + 2 && writable == 0);
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let mut world = world();
    if !world.published.is_empty() {
        return null_mut();
    }
    world
        .published
        .push((name.into_owned(), read_number, read_real));
    PUBLISHED
}

#[unsafe(no_mangle)]
extern "C" fn XPLMUnregisterDataAccessor(dataref: *mut c_void) {
    check(dataref == PUBLISHED && world().published.pop().is_some());
}

/// The dataref `name` that the plugin offers, or -1 without it.
#[unsafe(no_mangle)]
unsafe extern "C" fn stand_in_published(name: *const c_char) -> c_int {
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let found = world().published.first().cloned();
    match found.filter(|(known, ..)| *known == name) {
        Some((_, number, real)) => {
            let number = number(null_mut());
            check(real(null_mut()) == number as f32);
            number
        }
        None => -1,
    }
}

const DATAREFS: [&str; 8] = [
    "sim/operation/override/override_autopilot",
    "sim/joystick/servo_roll_ratio",
    "sim/joystick/servo_pitch_ratio",
    "sim/graphics/view/view_type",
    "sim/graphics/view/acf_matrix",
    "sim/graphics/view/projection_matrix_3d",
    "sim/aircraft/weight/acf_cgY_original",
    "sim/aircraft/weight/acf_cgZ_original",
];

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMFindDataRef(name: *const c_char) -> *mut c_void {
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let place = DATAREFS.iter().position(|known| *known == name);
    std::ptr::without_provenance_mut(place.map_or(0, |place| place + 1))
}

#[unsafe(no_mangle)]
extern "C" fn XPLMGetDatai(dataref: *mut c_void) -> c_int {
    check(matches!(dataref.addr(), 1 | 4));
    // The view is that of the 3D cockpit.
    if dataref.addr() == 4 {
        return 1_026;
    }
    world().engaged
}

/// The eye is a metre behind the origin, which is the centre of gravity, and looks forward at
/// 1.6 m by 1 m.
#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMGetDatavf(
    dataref: *mut c_void,
    values: *mut f32,
    offset: c_int,
    room: c_int,
) -> c_int {
    let mut matrix = [0.0_f32; 16];
    let numbers = match dataref.addr() {
        5 => [(0, 1.0), (5, 1.0), (10, 1.0), (14, -1.0), (15, 1.0)],
        6 => [(0, 1.25), (5, 2.0), (10, -1.0), (11, -1.0), (14, -0.1)],
        _ => return 0,
    };
    for (place, number) in numbers {
        if let Some(value) = matrix.get_mut::<usize>(place) {
            *value = number;
        }
    }
    check(offset == 0 && room == 16);
    unsafe { std::ptr::copy_nonoverlapping(matrix.as_ptr(), values, matrix.len()) }
    16
}

#[unsafe(no_mangle)]
extern "C" fn XPLMSetDatai(dataref: *mut c_void, value: c_int) {
    check(dataref.addr() == 1);
    world().engaged = value;
}

/// The servos stand still here.
#[unsafe(no_mangle)]
extern "C" fn XPLMGetDataf(dataref: *mut c_void) -> f32 {
    check(matches!(dataref.addr(), 2 | 3 | 7 | 8));
    if dataref.addr() < 4 { 0.1 } else { 0.0 }
}

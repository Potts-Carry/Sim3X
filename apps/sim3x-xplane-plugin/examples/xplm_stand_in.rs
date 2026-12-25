//! Stands in for X-Plane's `XPLM_64.dll`, for the test that loads the plugin without X-Plane.
//!
//! It keeps what the plugin registers, and the `stand_in_*` functions do what X-Plane and its
//! user would: a frame, the mouse, a command. It draws nothing.

#![cfg(windows)]
#![allow(unsafe_code, reason = "a C library, as the one it stands in for")]
#![allow(
    non_snake_case,
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    reason = "the names and the rules are those of X-Plane's SDK"
)]

#[allow(dead_code, reason = "the plugin uses more of it")]
#[path = "../src/raw.rs"]
mod raw;

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::null_mut;
use std::sync::{Mutex, MutexGuard, PoisonError};

use raw::{CommandHandler, CreateWindow, CustomizeAvionics, FlightLoop};

struct World {
    device: Option<CustomizeAvionics>,
    window: Option<CreateWindow>,
    window_visible: bool,
    frame: Option<FlightLoop>,
    /// Names of commands; the place is their reference, counted from 1.
    names: Vec<String>,
    handlers: Vec<(usize, CommandHandler, usize)>,
    mouse: Option<[c_int; 2]>,
    fitted: bool,
    volts: f32,
    /// The switch of the servos.
    engaged: c_int,
    log: String,
    wrong: u32,
}

// SAFETY: the references in it are never followed, and the test calls from one thread.
unsafe impl Send for World {}

static WORLD: Mutex<World> = Mutex::new(World {
    device: None,
    window: None,
    window_visible: false,
    frame: None,
    names: Vec::new(),
    handlers: Vec::new(),
    mouse: None,
    fitted: true,
    volts: 1.0,
    engaged: 0,
    log: String::new(),
    wrong: 0,
});

/// The world, which is never held while the plugin is called.
fn world() -> MutexGuard<'static, World> {
    WORLD.lock().unwrap_or_else(PoisonError::into_inner)
}

const DEVICE: *mut c_void = std::ptr::without_provenance_mut(0x51);
const WINDOW: *mut c_void = std::ptr::without_provenance_mut(0x52);

/// Notes that the plugin did what X-Plane does not allow.
fn check(right: bool) {
    if !right {
        let mut world = world();
        world.wrong = world.wrong.saturating_add(1);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMDebugString(text: *const c_char) {
    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    world().log.push_str(&text);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMRegisterAvionicsCallbacksEx(
    params: *mut CustomizeAvionics,
) -> *mut c_void {
    let params = unsafe { *params };
    // The size on 64 bits: two numbers and twelve pointers.
    if params.struct_size != 104 {
        return null_mut();
    }
    world().device = Some(params);
    DEVICE
}

#[unsafe(no_mangle)]
extern "C" fn XPLMUnregisterAvionicsCallbacks(device: *mut c_void) {
    check(device == DEVICE && world().device.take().is_some());
}

#[unsafe(no_mangle)]
extern "C" fn XPLMIsAvionicsBound(device: *mut c_void) -> c_int {
    check(device == DEVICE);
    c_int::from(world().fitted)
}

#[unsafe(no_mangle)]
extern "C" fn XPLMGetAvionicsBusVoltsRatio(device: *mut c_void) -> f32 {
    check(device == DEVICE);
    world().volts
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMIsCursorOverAvionics(
    device: *mut c_void,
    x: *mut c_int,
    y: *mut c_int,
) -> c_int {
    check(device == DEVICE);
    let Some([over_x, over_y]) = world().mouse else {
        return 0;
    };
    unsafe {
        *x = over_x;
        *y = over_y;
    }
    1
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMCreateWindowEx(params: *mut CreateWindow) -> *mut c_void {
    let params = unsafe { *params };
    // The size on 64 bits: six numbers, six pointers, two numbers and a pointer.
    if params.struct_size != 88 {
        return null_mut();
    }
    let mut world = world();
    world.window_visible = params.visible != 0;
    world.window = Some(params);
    WINDOW
}

#[unsafe(no_mangle)]
extern "C" fn XPLMDestroyWindow(window: *mut c_void) {
    check(window == WINDOW && world().window.take().is_some());
}

#[unsafe(no_mangle)]
extern "C" fn XPLMSetWindowIsVisible(window: *mut c_void, visible: c_int) {
    check(window == WINDOW);
    world().window_visible = visible != 0;
}

#[unsafe(no_mangle)]
extern "C" fn XPLMSetWindowGeometry(
    window: *mut c_void,
    left: c_int,
    top: c_int,
    right: c_int,
    bottom: c_int,
) {
    check(window == WINDOW && [left, top, right, bottom] == [0, 800, 1_280, 0]);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMGetScreenBoundsGlobal(
    left: *mut c_int,
    top: *mut c_int,
    right: *mut c_int,
    bottom: *mut c_int,
) {
    unsafe {
        *left = 0;
        *top = 800;
        *right = 1_280;
        *bottom = 0;
    }
}

#[unsafe(no_mangle)]
extern "C" fn XPLMRegisterFlightLoopCallback(callback: FlightLoop, _: f32, _: *mut c_void) {
    world().frame = Some(callback);
}

#[unsafe(no_mangle)]
extern "C" fn XPLMUnregisterFlightLoopCallback(_callback: FlightLoop, _: *mut c_void) {
    check(world().frame.take().is_some());
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMFindCommand(name: *const c_char) -> *mut c_void {
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    // One that this version of X-Plane does not have.
    if name.ends_with("nose_down") {
        return null_mut();
    }
    let mut world = world();
    world.names.push(name.into_owned());
    std::ptr::without_provenance_mut(world.names.len())
}

#[unsafe(no_mangle)]
extern "C" fn XPLMRegisterCommandHandler(
    command: *mut c_void,
    handler: CommandHandler,
    before: c_int,
    refcon: *mut c_void,
) {
    check(before == 1);
    let entry = (command.addr(), handler, refcon.addr());
    world().handlers.push(entry);
}

#[unsafe(no_mangle)]
extern "C" fn XPLMUnregisterCommandHandler(
    command: *mut c_void,
    _handler: CommandHandler,
    before: c_int,
    refcon: *mut c_void,
) {
    let mut world = world();
    let count = world.handlers.len();
    let gone = (command.addr(), refcon.addr());
    world
        .handlers
        .retain(|(known, _, index)| (*known, *index) != gone);
    let right = before == 1 && world.handlers.len() + 1 == count;
    drop(world);
    check(right);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMFindDataRef(name: *const c_char) -> *mut c_void {
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let known = [
        "sim/operation/override/override_autopilot",
        "sim/joystick/servo_roll_ratio",
        "sim/joystick/servo_pitch_ratio",
    ];
    let place = known.iter().position(|known| *known == name);
    std::ptr::without_provenance_mut(place.map_or(0, |place| place + 1))
}

#[unsafe(no_mangle)]
extern "C" fn XPLMGetDatai(dataref: *mut c_void) -> c_int {
    check(dataref.addr() == 1);
    world().engaged
}

#[unsafe(no_mangle)]
extern "C" fn XPLMSetDatai(dataref: *mut c_void, value: c_int) {
    check(dataref.addr() == 1);
    world().engaged = value;
}

/// The servos stand still here.
#[unsafe(no_mangle)]
extern "C" fn XPLMGetDataf(dataref: *mut c_void) -> f32 {
    check(matches!(dataref.addr(), 2 | 3));
    0.1
}

/// Engages the servos if `engage` is 1, and tells whether they are.
#[unsafe(no_mangle)]
extern "C" fn stand_in_servos(engage: c_int) -> c_int {
    let mut world = world();
    if engage == 1 {
        world.engaged = 1;
    }
    world.engaged
}

#[unsafe(no_mangle)]
unsafe extern "C" fn XPLMGenerateTextureNumbers(numbers: *mut c_int, count: c_int) {
    check(count == 1);
    unsafe { *numbers = 7 }
}

#[unsafe(no_mangle)]
extern "C" fn XPLMBindTexture2d(number: c_int, unit: c_int) {
    check(number == 7 && unit == 0);
}

#[unsafe(no_mangle)]
extern "C" fn XPLMSetGraphicsState(
    _: c_int,
    units: c_int,
    _: c_int,
    _: c_int,
    _: c_int,
    _: c_int,
    _: c_int,
) {
    check(units == 1);
}

/// Draws the device as X-Plane does: 1 if X-Plane would draw its own instrument.
#[unsafe(no_mangle)]
extern "C" fn stand_in_draw() -> c_int {
    let device = world().device;
    let Some((device, draw)) = device.and_then(|device| Some((device, device.draw_before?))) else {
        return 1;
    };
    draw(device.device, 1, device.refcon)
}

/// Goes on by a frame.
#[unsafe(no_mangle)]
extern "C" fn stand_in_frame() {
    let frame = world().frame;
    if let Some(frame) = frame {
        check(frame(0.0, 0.0, 0, null_mut()) == -1.0);
    }
}

/// Puts the mouse over a texel of the screen, or with a negative one elsewhere.
#[unsafe(no_mangle)]
extern "C" fn stand_in_mouse(x: c_int, y: c_int) {
    world().mouse = (x >= 0).then_some([x, y]);
}

/// Works the mouse button; -1 if no window took it.
#[unsafe(no_mangle)]
extern "C" fn stand_in_click(status: c_int) -> c_int {
    let (window, visible) = {
        let world = world();
        (world.window, world.window_visible)
    };
    match window.and_then(|window| Some((window, window.click?))) {
        Some((window, click)) if visible => click(WINDOW, 5, 5, status, window.refcon),
        _ => -1,
    }
}

/// Begins (0) or ends (2) a command by the number of its place in the plugin's list, counted
/// from 0; 1 if X-Plane would go on with it.
#[unsafe(no_mangle)]
extern "C" fn stand_in_command(index: usize, phase: c_int) -> c_int {
    let found = world()
        .handlers
        .iter()
        .find(|entry| entry.2 == index)
        .copied();
    found.map_or(1, |(command, handler, index)| {
        let [command, index] = [command, index].map(std::ptr::without_provenance_mut);
        handler(command, phase, index)
    })
}

/// Loads an aircraft that has the device or not, with so much of its voltage.
#[unsafe(no_mangle)]
extern "C" fn stand_in_aircraft(fitted: c_int, volts: f32) {
    let mut world = world();
    world.fitted = fitted != 0;
    world.volts = volts;
}

/// How many things of the plugin X-Plane still has, and how often it did what is not allowed.
#[unsafe(no_mangle)]
extern "C" fn stand_in_left() -> u64 {
    let world = world();
    let left = world.handlers.len()
        + usize::from(world.device.is_some())
        + usize::from(world.window.is_some())
        + usize::from(world.frame.is_some());
    ((left as u64) << 32) | u64::from(world.wrong)
}

/// Copies the log to `to`, which has room for `room` bytes, and returns its length.
#[unsafe(no_mangle)]
unsafe extern "C" fn stand_in_log(to: *mut u8, room: usize) -> usize {
    let world = world();
    let length = world.log.len().min(room);
    unsafe { std::ptr::copy_nonoverlapping(world.log.as_ptr(), to, length) }
    length
}

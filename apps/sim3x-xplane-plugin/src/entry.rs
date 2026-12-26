//! What X-Plane calls. Everything here runs on X-Plane's main thread, and nothing panics
//! through to it.

#![allow(
    unsafe_code,
    reason = "X-Plane finds the plugin's functions by their C names"
)]

use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::null_mut;

use sim3x_cockpit::contained;

use crate::plugin::Plugin;
use crate::raw::{
    CreateWindow, CustomizeAvionics, DECORATION_SELF, DEVICE_G1000_PFD_1, LAYER_FLIGHT_OVERLAY,
    MESSAGE_PLANE_LOADED,
};
use crate::sim::Sim;
use crate::yoke::{self, Yoke};

/// The room X-Plane gives for each text of `XPluginStart`, bytes.
const TEXT: usize = 256;

thread_local! {
    /// The plugin while it is enabled. X-Plane may call back in the middle of a call of ours;
    /// the plugin is then in use, and the call is answered as if it were not there.
    static PLUGIN: RefCell<Option<Plugin>> = const { RefCell::new(None) };
    /// The buttons on the yoke while the plugin is enabled. They stay when the plugin above is
    /// gone after a panic, or never was: the pilot's disconnect works without a screen.
    static YOKE: RefCell<Option<Yoke>> = const { RefCell::new(None) };
}

/// Does `work`, or answers `otherwise` if it panics. The plugin is then dropped: what has gone
/// wrong once in a frame goes wrong in the next.
fn guarded<T>(otherwise: T, work: impl FnOnce() -> T) -> T {
    if let Some(done) = contained(work) {
        return done;
    }
    // Dropping it may panic too; then it stays, and answers for itself.
    contained(end);
    otherwise
}

/// Does `work` with the plugin, or answers `otherwise` without one.
fn with<T: Copy>(otherwise: T, work: impl FnOnce(&mut Plugin) -> T) -> T {
    guarded(otherwise, || {
        PLUGIN.with(|plugin| {
            let Ok(mut plugin) = plugin.try_borrow_mut() else {
                return otherwise;
            };
            plugin.as_mut().map_or(otherwise, work)
        })
    })
}

/// Ends the plugin. It is taken out first, so that X-Plane finds none while it goes.
fn end() {
    let plugin = PLUGIN.with(|plugin| plugin.try_borrow_mut().ok()?.take());
    drop(plugin);
}

/// Puts what is made of X-Plane into its `place`, and says whether there is anything.
fn put<T>(place: &RefCell<Option<T>>, made: Option<T>) -> bool {
    let made_any = made.is_some();
    let Ok(mut place) = place.try_borrow_mut() else {
        return false;
    };
    *place = made;
    made_any
}

/// Ends all there is.
fn rest() {
    guarded((), end);
    guarded((), || drop(YOKE.take()));
}

/// Writes `text` where X-Plane wants it.
///
/// # Safety
///
/// `to` is null or has room for [`TEXT`] bytes.
unsafe fn write(to: *mut c_char, text: &CStr) {
    let bytes = text.to_bytes_with_nul();
    if to.is_null() || bytes.len() > TEXT {
        return;
    }
    // SAFETY: there is room for the text by the check and the caller's word, and X-Plane's
    // memory does not overlap a constant of ours.
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), to, bytes.len()) }
}

/// X-Plane has loaded the plugin and asks for its name, its signature and what it is.
///
/// # Safety
///
/// Each argument has room for 256 bytes, as X-Plane gives it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn XPluginStart(
    name: *mut c_char,
    signature: *mut c_char,
    description: *mut c_char,
) -> c_int {
    for (to, text) in [
        (name, c"Sim3X"),
        (signature, c"sim3x.cockpit"),
        (description, c"Shows the Sim3X panel on the pilot's screen."),
    ] {
        // SAFETY: the caller's word.
        unsafe { write(to, text) }
    }
    1
}

/// X-Plane is about to unload the plugin.
#[unsafe(no_mangle)]
pub extern "C" fn XPluginStop() {
    rest();
}

/// The plugin is to work from now on.
#[unsafe(no_mangle)]
pub extern "C" fn XPluginEnable() -> c_int {
    // SAFETY: X-Plane calls this on its main thread. What keeps the `Sim` is in variables of
    // this thread and is dropped before `XPluginStop` returns.
    let sim = unsafe { Sim::on_this_thread() };
    let yoke = guarded(false, || YOKE.with(|place| put(place, Yoke::enable(sim))));
    let shown = guarded(false, || {
        PLUGIN.with(|place| put(place, Plugin::enable(sim)))
    });
    c_int::from(yoke || shown)
}

/// The plugin is to rest.
#[unsafe(no_mangle)]
pub extern "C" fn XPluginDisable() {
    rest();
}

/// Something happened in X-Plane.
#[unsafe(no_mangle)]
pub extern "C" fn XPluginReceiveMessage(_from: c_int, message: c_int, param: *mut c_void) {
    // The parameter is the number of the aircraft; 0 is the user's.
    if message == MESSAGE_PLANE_LOADED && param.is_null() {
        with((), Plugin::change_aircraft);
    }
}

/// The pilot's screen, with the callbacks for it.
pub(crate) const fn device() -> CustomizeAvionics {
    CustomizeAvionics {
        struct_size: 0,
        device: DEVICE_G1000_PFD_1,
        draw_before: Some(draw_device),
        draw_after: None,
        bezel_click: None,
        bezel_right_click: None,
        bezel_scroll: Some(scroll_bezel),
        bezel_cursor: None,
        screen_touch: Some(touch_device),
        screen_right_touch: None,
        screen_scroll: Some(scroll_device),
        screen_cursor: None,
        keyboard: None,
        refcon: null_mut(),
    }
}

/// The window nobody sees, with the callbacks for it.
pub(crate) const fn window() -> CreateWindow {
    CreateWindow {
        struct_size: 0,
        left: 0,
        top: 1,
        right: 1,
        bottom: 0,
        visible: 0,
        draw: Some(draw_window),
        click: Some(click_window),
        key: Some(key_window),
        cursor: Some(cursor_window),
        wheel: Some(scroll_window),
        refcon: null_mut(),
        decoration: DECORATION_SELF,
        layer: LAYER_FLIGHT_OVERLAY,
        right_click: None,
    }
}

/// 1 has X-Plane draw its own instrument.
extern "C" fn draw_device(_device: c_int, _before: c_int, _: *mut c_void) -> c_int {
    with(1, |plugin| c_int::from(plugin.draw()))
}

extern "C" fn touch_device(x: c_int, y: c_int, status: c_int, _: *mut c_void) -> c_int {
    with(0, |plugin| c_int::from(plugin.touch([x, y], status)))
}

extern "C" fn scroll_device(
    x: c_int,
    y: c_int,
    wheel: c_int,
    clicks: c_int,
    _: *mut c_void,
) -> c_int {
    // The second wheel turns sideways.
    if wheel != 0 {
        return 0;
    }
    with(0, |plugin| c_int::from(plugin.wheel_at([x, y], clicks)))
}

/// The knobs around the screen are X-Plane's, which has a command for each. This only notes
/// that the wheel was turned there.
extern "C" fn scroll_bezel(
    _x: c_int,
    _y: c_int,
    _wheel: c_int,
    clicks: c_int,
    _: *mut c_void,
) -> c_int {
    with((), |plugin| {
        plugin.tell_wheel("beside X-Plane's enlarged screen", clicks);
    });
    0
}

extern "C" fn draw_window(_window: *mut c_void, _: *mut c_void) {}

extern "C" fn click_window(
    _window: *mut c_void,
    _x: c_int,
    _y: c_int,
    status: c_int,
    _: *mut c_void,
) -> c_int {
    with((), |plugin| plugin.click(status));
    1
}

extern "C" fn key_window(
    _window: *mut c_void,
    _key: c_char,
    _flags: c_int,
    _virtual_key: c_char,
    _: *mut c_void,
    _losing_focus: c_int,
) {
}

/// 0 leaves the cursor to X-Plane.
extern "C" fn cursor_window(_window: *mut c_void, _x: c_int, _y: c_int, _: *mut c_void) -> c_int {
    0
}

extern "C" fn scroll_window(
    _window: *mut c_void,
    _x: c_int,
    _y: c_int,
    wheel: c_int,
    clicks: c_int,
    _: *mut c_void,
) -> c_int {
    if wheel == 0 {
        with((), |plugin| plugin.wheel(clicks));
    }
    1
}

/// Every frame, until told otherwise.
pub(crate) extern "C" fn frame(_: f32, _: f32, _: c_int, _: *mut c_void) -> f32 {
    with((), Plugin::step);
    -1.0
}

/// 1 lets X-Plane go on with the command.
pub(crate) extern "C" fn command(_command: *mut c_void, phase: c_int, index: *mut c_void) -> c_int {
    with(1, |plugin| c_int::from(plugin.command(index.addr(), phase)))
}

/// Notes a button on the yoke. X-Plane goes on with the command always: it moves the trim, and
/// its own autopilot is off already.
pub(crate) extern "C" fn yoke_command(
    _command: *mut c_void,
    phase: c_int,
    index: *mut c_void,
) -> c_int {
    contained(|| yoke::command(index.addr(), phase));
    1
}

/// The yoke's buttons as a whole number.
pub(crate) extern "C" fn yoke_number(_: *mut c_void) -> c_int {
    contained(yoke::number).map_or(0, c_int::from)
}

/// The yoke's buttons as a real number.
pub(crate) extern "C" fn yoke_real(_: *mut c_void) -> f32 {
    contained(yoke::number).map_or(0.0, f32::from)
}

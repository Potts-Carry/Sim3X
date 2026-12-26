//! Safe calls of X-Plane.

#![allow(unsafe_code, reason = "X-Plane's SDK is a C library")]

use std::ffi::{CStr, CString, c_int, c_void};
use std::marker::PhantomData;
use std::path::PathBuf;
use std::ptr::NonNull;

use crate::raw::{
    CommandHandler, CreateWindow, CustomizeAvionics, FlightLoop, NotGiven, ReadNumber, ReadReal,
    TYPE_INT_AND_FLOAT,
};

/// The room X-Plane's SDK asks for the name of an aircraft's file, bytes.
const NAME: usize = 256;
/// And for the path of it.
const PATH: usize = 512;

#[link(name = "XPLM_64", kind = "raw-dylib")]
unsafe extern "C" {
    fn XPLMDebugString(text: *const std::ffi::c_char);
    fn XPLMRegisterAvionicsCallbacksEx(params: *mut CustomizeAvionics) -> *mut c_void;
    fn XPLMUnregisterAvionicsCallbacks(device: *mut c_void);
    fn XPLMIsAvionicsBound(device: *mut c_void) -> c_int;
    fn XPLMGetAvionicsBusVoltsRatio(device: *mut c_void) -> f32;
    fn XPLMIsCursorOverAvionics(device: *mut c_void, x: *mut c_int, y: *mut c_int) -> c_int;
    fn XPLMCreateWindowEx(params: *mut CreateWindow) -> *mut c_void;
    fn XPLMDestroyWindow(window: *mut c_void);
    fn XPLMSetWindowIsVisible(window: *mut c_void, visible: c_int);
    fn XPLMSetWindowGeometry(
        window: *mut c_void,
        left: c_int,
        top: c_int,
        right: c_int,
        bottom: c_int,
    );
    fn XPLMGetScreenBoundsGlobal(
        left: *mut c_int,
        top: *mut c_int,
        right: *mut c_int,
        bottom: *mut c_int,
    );
    fn XPLMRegisterFlightLoopCallback(callback: FlightLoop, interval: f32, refcon: *mut c_void);
    fn XPLMUnregisterFlightLoopCallback(callback: FlightLoop, refcon: *mut c_void);
    fn XPLMFindCommand(name: *const std::ffi::c_char) -> *mut c_void;
    fn XPLMRegisterCommandHandler(
        command: *mut c_void,
        handler: CommandHandler,
        before: c_int,
        refcon: *mut c_void,
    );
    fn XPLMUnregisterCommandHandler(
        command: *mut c_void,
        handler: CommandHandler,
        before: c_int,
        refcon: *mut c_void,
    );
    fn XPLMFindDataRef(name: *const std::ffi::c_char) -> *mut c_void;
    fn XPLMRegisterDataAccessor(
        name: *const std::ffi::c_char,
        kind: c_int,
        writable: c_int,
        read_number: ReadNumber,
        write_number: NotGiven,
        read_real: ReadReal,
        write_real: NotGiven,
        read_double: NotGiven,
        write_double: NotGiven,
        read_numbers: NotGiven,
        write_numbers: NotGiven,
        read_reals: NotGiven,
        write_reals: NotGiven,
        read_bytes: NotGiven,
        write_bytes: NotGiven,
        read_refcon: *mut c_void,
        write_refcon: *mut c_void,
    ) -> *mut c_void;
    fn XPLMUnregisterDataAccessor(dataref: *mut c_void);
    fn XPLMGetDatai(dataref: *mut c_void) -> c_int;
    fn XPLMSetDatai(dataref: *mut c_void, value: c_int);
    fn XPLMGetDataf(dataref: *mut c_void) -> f32;
    fn XPLMGetDatavf(dataref: *mut c_void, values: *mut f32, offset: c_int, room: c_int) -> c_int;
    fn XPLMGetMouseLocationGlobal(x: *mut c_int, y: *mut c_int);
    fn XPLMGetNthAircraftModel(
        index: c_int,
        name: *mut std::ffi::c_char,
        path: *mut std::ffi::c_char,
    );
    fn XPLMGenerateTextureNumbers(numbers: *mut c_int, count: c_int);
    fn XPLMBindTexture2d(number: c_int, unit: c_int);
    fn XPLMSetGraphicsState(
        fog: c_int,
        units: c_int,
        lighting: c_int,
        alpha_test: c_int,
        blending: c_int,
        depth_test: c_int,
        depth_write: c_int,
    );
}

/// X-Plane, on the only thread that may call it. It cannot be sent to another.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sim(PhantomData<*mut ()>);

impl Sim {
    /// X-Plane, which has just called this plugin.
    ///
    /// # Safety
    ///
    /// This is X-Plane's main thread, and the `Sim` is gone when `XPluginStop` returns.
    pub(crate) const unsafe fn on_this_thread() -> Self {
        Self(PhantomData)
    }

    /// Writes a line to X-Plane's log.
    pub(crate) fn log(self, line: &str) {
        let Ok(line) = CString::new(format!("[sim3x] {line}\n")) else {
            return;
        };
        // SAFETY: X-Plane's thread, and a string that ends and that it only reads.
        unsafe { XPLMDebugString(line.as_ptr()) }
    }

    /// Has the callbacks of `params` draw a device and take the mouse on it.
    pub(crate) fn customize(self, mut params: CustomizeAvionics) -> Option<Device> {
        params.struct_size = size_of::<CustomizeAvionics>() as c_int;
        // SAFETY: X-Plane's thread, and a structure of the size it says, which X-Plane copies.
        let handle = unsafe { XPLMRegisterAvionicsCallbacksEx(&raw mut params) };
        NonNull::new(handle).map(|handle| Device { handle, _sim: self })
    }

    /// Opens a window. Every callback of `params` must be there but the right click's.
    pub(crate) fn open_window(self, mut params: CreateWindow) -> Option<Window> {
        params.struct_size = size_of::<CreateWindow>() as c_int;
        let whole = params.draw.is_some()
            && params.click.is_some()
            && params.key.is_some()
            && params.cursor.is_some()
            && params.wheel.is_some();
        if !whole {
            return None;
        }
        // SAFETY: X-Plane's thread, and a structure of the size it says with the callbacks
        // X-Plane calls without a look, which it copies.
        let handle = unsafe { XPLMCreateWindowEx(&raw mut params) };
        NonNull::new(handle).map(|handle| Window { handle, sim: self })
    }

    /// Has `callback` called in every frame.
    pub(crate) fn every_frame(self, callback: FlightLoop) -> EveryFrame {
        // SAFETY: X-Plane's thread; the callback is in this plugin and taken back before it is
        // unloaded, when `EveryFrame` is dropped.
        unsafe { XPLMRegisterFlightLoopCallback(callback, -1.0, std::ptr::null_mut()) }
        EveryFrame {
            callback,
            _sim: self,
        }
    }

    /// Has `handler` called before X-Plane for every one of the commands `names` it knows, with
    /// the command's place there for a reference.
    pub(crate) fn take_commands<const N: usize>(
        self,
        names: [&str; N],
        handler: CommandHandler,
    ) -> TakenCommands {
        let mut taken = Vec::with_capacity(N);
        for (index, name) in names.into_iter().enumerate() {
            let Ok(name) = CString::new(name) else {
                continue;
            };
            // SAFETY: X-Plane's thread, and a string that ends and that it only reads.
            let known = unsafe { XPLMFindCommand(name.as_ptr()) };
            if known.is_null() {
                continue;
            }
            // SAFETY: X-Plane's thread, and a command it has just given; the handler is taken
            // back before the plugin is unloaded, when `TakenCommands` is dropped. The
            // reference is a number, and nobody reads from it.
            unsafe { XPLMRegisterCommandHandler(known, handler, 1, reference(index)) }
            taken.push((known, index));
        }
        TakenCommands {
            taken,
            handler,
            _sim: self,
        }
    }

    /// Offers a dataref `name` to all others, who can read it as a whole number or a real one.
    pub(crate) fn publish(
        self,
        name: &str,
        number: ReadNumber,
        real: ReadReal,
    ) -> Option<Published> {
        let name = CString::new(name).ok()?;
        let nothing = std::ptr::null_mut();
        // SAFETY: X-Plane's thread, a string that ends and that it only reads, and the two
        // functions for the two types that are named; the dataref is taken back before the
        // plugin is unloaded, when `Published` is dropped.
        let handle = unsafe {
            XPLMRegisterDataAccessor(
                name.as_ptr(),
                TYPE_INT_AND_FLOAT,
                0,
                number,
                None,
                real,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                nothing,
                nothing,
            )
        };
        NonNull::new(handle).map(|handle| Published { handle, _sim: self })
    }

    /// The dataref `name`, if X-Plane has it.
    pub(crate) fn dataref(self, name: &str) -> Option<DataRef> {
        let name = CString::new(name).ok()?;
        // SAFETY: X-Plane's thread, and a string that ends and that it only reads.
        let handle = unsafe { XPLMFindDataRef(name.as_ptr()) };
        NonNull::new(handle).map(|handle| DataRef { handle, _sim: self })
    }

    /// Where the mouse is on the desktop, from its lower left corner.
    pub(crate) fn mouse(self) -> [c_int; 2] {
        let [mut x, mut y] = [0; 2];
        // SAFETY: X-Plane's thread, and the two numbers outlive the call.
        unsafe { XPLMGetMouseLocationGlobal(&raw mut x, &raw mut y) }
        [x, y]
    }

    /// The part of the desktop X-Plane has: left, top, right and bottom.
    pub(crate) fn screen_bounds(self) -> [c_int; 4] {
        let [mut left, mut top, mut right, mut bottom] = [0; 4];
        // SAFETY: X-Plane's thread, and the four numbers outlive the call.
        unsafe {
            XPLMGetScreenBoundsGlobal(&raw mut left, &raw mut top, &raw mut right, &raw mut bottom);
        }
        [left, top, right, bottom]
    }

    /// The file of the user's aircraft.
    pub(crate) fn aircraft(self) -> Option<PathBuf> {
        let mut name = [0_u8; NAME];
        let mut path = [0_u8; PATH];
        // SAFETY: X-Plane's thread, and as much room for the two texts as its SDK asks for.
        unsafe { XPLMGetNthAircraftModel(0, name.as_mut_ptr().cast(), path.as_mut_ptr().cast()) }
        let path = CStr::from_bytes_until_nul(&path).ok()?.to_str().ok()?;
        (!path.is_empty()).then(|| PathBuf::from(path))
    }

    /// A new number for a texture, or 0 if there is none.
    pub(crate) fn texture_number(self) -> c_int {
        let mut number = 0;
        // SAFETY: X-Plane's thread, and room for the one number that is asked for.
        unsafe { XPLMGenerateTextureNumbers(&raw mut number, 1) }
        number
    }

    /// Has OpenGL draw with the texture `number`, over what is there.
    pub(crate) fn draw_with_texture(self, number: c_int) {
        // SAFETY: X-Plane's thread; it only sets OpenGL's state.
        unsafe { XPLMSetGraphicsState(0, 1, 0, 0, 0, 0, 0) }
        // SAFETY: X-Plane's thread, a number it gave, and the first unit, which is always there.
        unsafe { XPLMBindTexture2d(number, 0) }
    }
}

/// A number as a callback's reference.
const fn reference(index: usize) -> *mut c_void {
    std::ptr::without_provenance_mut(index)
}

/// A value of X-Plane. It is there for as long as X-Plane runs.
#[derive(Debug, Clone, Copy)]
pub(crate) struct DataRef {
    handle: NonNull<c_void>,
    _sim: Sim,
}

impl DataRef {
    /// Whether a switch is on.
    pub(crate) fn is_on(self) -> bool {
        self.whole_number() != 0
    }

    /// The value as a whole number.
    pub(crate) fn whole_number(self) -> c_int {
        // SAFETY: X-Plane's thread, and a handle it gave.
        unsafe { XPLMGetDatai(self.handle.as_ptr()) }
    }

    /// The first `N` numbers of a row. Those X-Plane does not have are 0.
    pub(crate) fn numbers<const N: usize>(self) -> [f32; N] {
        let mut numbers = [0.0; N];
        // SAFETY: as in `whole_number`, and there is room for as many numbers as it is told.
        unsafe { XPLMGetDatavf(self.handle.as_ptr(), numbers.as_mut_ptr(), 0, N as c_int) };
        numbers
    }

    /// Turns a switch off.
    pub(crate) fn turn_off(self) {
        // SAFETY: as in `whole_number`.
        unsafe { XPLMSetDatai(self.handle.as_ptr(), 0) }
    }

    /// The value as a number.
    pub(crate) fn number(self) -> f32 {
        // SAFETY: as in `whole_number`.
        unsafe { XPLMGetDataf(self.handle.as_ptr()) }
    }
}

/// A dataref of this plugin, until it is dropped.
#[derive(Debug)]
pub(crate) struct Published {
    handle: NonNull<c_void>,
    _sim: Sim,
}

impl Drop for Published {
    fn drop(&mut self) {
        // SAFETY: X-Plane's thread, and a handle it gave; this gives it back, once.
        unsafe { XPLMUnregisterDataAccessor(self.handle.as_ptr()) }
    }
}

/// A device of the cockpit that this plugin draws, until it is dropped.
#[derive(Debug)]
pub(crate) struct Device {
    handle: NonNull<c_void>,
    _sim: Sim,
}

impl Device {
    /// Whether the aircraft has the device.
    pub(crate) fn is_fitted(&self) -> bool {
        // SAFETY: X-Plane's thread, and a handle it gave that has not been given back.
        unsafe { XPLMIsAvionicsBound(self.handle.as_ptr()) != 0 }
    }

    /// Whether it has power. One that is not in the aircraft, but in a window, always has.
    pub(crate) fn is_powered(&self) -> bool {
        self.volts_ratio() != 0.0
    }

    /// The volts of its bus, 1 for the nominal ones; -1 if it is not in the aircraft.
    pub(crate) fn volts_ratio(&self) -> f32 {
        // SAFETY: as in `is_fitted`.
        unsafe { XPLMGetAvionicsBusVoltsRatio(self.handle.as_ptr()) }
    }

    /// The texel of the screen under the mouse, counted from its lower left corner.
    pub(crate) fn under_mouse(&self) -> Option<[c_int; 2]> {
        let [mut x, mut y] = [0; 2];
        // SAFETY: as in `is_fitted`, and the two numbers outlive the call.
        let over =
            unsafe { XPLMIsCursorOverAvionics(self.handle.as_ptr(), &raw mut x, &raw mut y) };
        (over != 0).then_some([x, y])
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        // SAFETY: as in `is_fitted`; this gives it back, once.
        unsafe { XPLMUnregisterAvionicsCallbacks(self.handle.as_ptr()) }
    }
}

/// A window over all of X-Plane's, until it is dropped.
#[derive(Debug)]
pub(crate) struct Window {
    handle: NonNull<c_void>,
    sim: Sim,
}

impl Window {
    /// Puts the window over everything X-Plane shows.
    pub(crate) fn show(&self) {
        let [left, top, right, bottom] = self.sim.screen_bounds();
        // SAFETY: X-Plane's thread, and a window it gave that has not been destroyed.
        unsafe { XPLMSetWindowGeometry(self.handle.as_ptr(), left, top, right, bottom) }
        // SAFETY: as above.
        unsafe { XPLMSetWindowIsVisible(self.handle.as_ptr(), 1) }
    }

    /// Takes the window away.
    pub(crate) fn hide(&self) {
        // SAFETY: as in `show`.
        unsafe { XPLMSetWindowIsVisible(self.handle.as_ptr(), 0) }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: as in `show`; this destroys it, once.
        unsafe { XPLMDestroyWindow(self.handle.as_ptr()) }
    }
}

/// A callback for every frame, until it is dropped.
#[derive(Debug)]
pub(crate) struct EveryFrame {
    callback: FlightLoop,
    _sim: Sim,
}

impl Drop for EveryFrame {
    fn drop(&mut self) {
        // SAFETY: X-Plane's thread, and the callback and the reference it was registered with.
        unsafe { XPLMUnregisterFlightLoopCallback(self.callback, std::ptr::null_mut()) }
    }
}

/// Commands that come to this plugin first, until it is dropped.
#[derive(Debug)]
pub(crate) struct TakenCommands {
    taken: Vec<(*mut c_void, usize)>,
    handler: CommandHandler,
    _sim: Sim,
}

impl TakenCommands {
    /// How many X-Plane knows.
    pub(crate) const fn count(&self) -> usize {
        self.taken.len()
    }
}

impl Drop for TakenCommands {
    fn drop(&mut self) {
        for (command, index) in &self.taken {
            // SAFETY: X-Plane's thread, and the command, the handler and the reference it was
            // registered with.
            unsafe { XPLMUnregisterCommandHandler(*command, self.handler, 1, reference(*index)) }
        }
    }
}

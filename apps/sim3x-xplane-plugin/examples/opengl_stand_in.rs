//! Stands in for `opengl32.dll`, for the test that loads the plugin without X-Plane.
//!
//! It draws nothing. It knows of a rectangle whether X-Plane 12 would show it: only if its
//! corners go clockwise and no sampler is bound, since X-Plane leaves out the backs of things and
//! has a sampler of its own bound when a plugin draws.

#![cfg(windows)]
#![allow(unsafe_code, reason = "a C library, as the one it stands in for")]
#![allow(
    non_snake_case,
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    reason = "the names and the rules are those of OpenGL"
)]

use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::ptr::null_mut;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The sampler X-Plane has bound.
const THEIRS: c_uint = 5;
const SAMPLER_BINDING: c_uint = 0x8919;

struct Drawing {
    /// Whether it has all that a shared picture needs.
    shares: bool,
    /// Whether the graphics processor is done with everything.
    idle: bool,
    /// What was made so far, for their numbers.
    made: usize,
    /// What was asked about shared textures, in its order.
    events: String,
    sampler: c_uint,
    corners: Vec<[f32; 2]>,
    shown: bool,
}

static DRAWING: Mutex<Drawing> = Mutex::new(Drawing {
    shares: false,
    idle: true,
    made: 0,
    events: String::new(),
    sampler: THEIRS,
    corners: Vec::new(),
    shown: false,
});

fn drawing() -> MutexGuard<'static, Drawing> {
    DRAWING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Twice the area within `corners`, negative if they go clockwise with `y` upward.
fn area(corners: &[[f32; 2]]) -> f32 {
    let next = corners.iter().cycle().skip(1);
    let sides = corners.iter().zip(next);
    sides.map(|([x, y], [u, v])| x * v - u * y).sum()
}

/// Whether the rectangle drawn last would be seen, and X-Plane's sampler is bound again. It
/// forgets the rectangle.
#[unsafe(no_mangle)]
extern "C" fn stand_in_shown() -> c_int {
    let mut drawing = drawing();
    let shown = std::mem::take(&mut drawing.shown);
    c_int::from(shown && drawing.sampler == THEIRS)
}

extern "system" fn bind_sampler(_unit: c_uint, sampler: c_uint) {
    drawing().sampler = sampler;
}

#[unsafe(no_mangle)]
unsafe extern "system" fn wglGetProcAddress(name: *const c_char) -> *mut c_void {
    let name = unsafe { CStr::from_ptr(name) };
    if let Some((_, function)) = SHARING.iter().find(|(known, _)| *known == name) {
        return function();
    }
    if name == c"glBindSampler" {
        return bind_sampler as *mut c_void;
    }
    if name == c"glGetUnsignedBytei_vEXT" {
        return bytes as *mut c_void;
    }
    null_mut()
}

unsafe extern "system" fn bytes(what: c_uint, index: c_uint, into: *mut u8) {
    if (what, index) == (0x9597, 0) {
        let uuid: [u8; 16] = std::array::from_fn(|place| place as u8);
        unsafe { std::ptr::copy_nonoverlapping(uuid.as_ptr(), into, uuid.len()) }
    }
}

/// It can share memory, but not say when a picture in it is finished.
#[unsafe(no_mangle)]
extern "system" fn glGetString(what: c_uint) -> *const c_char {
    match what {
        0x1F03 if drawing().shares => {
            c"GL_EXT_memory_object GL_EXT_memory_object_win32 GL_EXT_semaphore GL_EXT_semaphore_win32"
                .as_ptr()
        }
        0x1F03 => c"GL_EXT_memory_object GL_EXT_memory_object_win32 GL_EXT_semaphore_fd".as_ptr(),
        _ => c"stand-in".as_ptr(),
    }
}

#[unsafe(no_mangle)]
extern "system" fn wglGetCurrentContext() -> *mut c_void {
    std::ptr::without_provenance_mut(1)
}

#[unsafe(no_mangle)]
unsafe extern "system" fn glGetIntegerv(what: c_uint, into: *mut c_int) {
    if what == SAMPLER_BINDING {
        unsafe { *into = drawing().sampler.cast_signed() }
    }
}

#[unsafe(no_mangle)]
extern "system" fn glBegin(_mode: c_uint) {
    drawing().corners.clear();
}

#[unsafe(no_mangle)]
extern "system" fn glVertex2f(x: f32, y: f32) {
    drawing().corners.push([x, y]);
}

#[unsafe(no_mangle)]
extern "system" fn glEnd() {
    let mut drawing = drawing();
    drawing.shown = drawing.sampler == 0 && area(&drawing.corners) < 0.0;
    if drawing.shares {
        drawing.events.push_str("draw; ");
    }
}

#[unsafe(no_mangle)]
extern "system" fn glTexCoord2f(_s: f32, _t: f32) {}

#[unsafe(no_mangle)]
extern "system" fn glColor4f(_red: f32, _green: f32, _blue: f32, _alpha: f32) {}

#[unsafe(no_mangle)]
extern "system" fn glPushClientAttrib(_mask: c_uint) {}

#[unsafe(no_mangle)]
extern "system" fn glPopClientAttrib() {}

#[unsafe(no_mangle)]
extern "system" fn glPixelStorei(_what: c_uint, _value: c_int) {}

#[unsafe(no_mangle)]
extern "system" fn glTexParameteri(_target: c_uint, _what: c_uint, _value: c_int) {}

#[unsafe(no_mangle)]
extern "system" fn glDeleteTextures(_count: c_int, _numbers: *const c_uint) {}

#[unsafe(no_mangle)]
extern "system" fn glTexImage2D(
    _target: c_uint,
    _level: c_int,
    _internal: c_int,
    _width: c_int,
    _height: c_int,
    _border: c_int,
    _format: c_uint,
    _kind: c_uint,
    _pixels: *const c_void,
) {
}

#[unsafe(no_mangle)]
extern "system" fn glTexSubImage2D(
    _target: c_uint,
    _level: c_int,
    _x: c_int,
    _y: c_int,
    _width: c_int,
    _height: c_int,
    _format: c_uint,
    _kind: c_uint,
    _pixels: *const c_void,
) {
}

/// Whether it has all that a shared picture needs, and whether the graphics processor is done.
#[unsafe(no_mangle)]
extern "C" fn stand_in_shares(shares: c_int, idle: c_int) {
    let mut drawing = drawing();
    drawing.shares = shares != 0;
    drawing.idle = idle != 0;
}

/// What was asked about shared textures since the last call. It gives the length.
#[unsafe(no_mangle)]
unsafe extern "C" fn stand_in_events(into: *mut u8, room: usize) -> usize {
    let events = std::mem::take(&mut drawing().events);
    let length = events.len().min(room);
    unsafe { std::ptr::copy_nonoverlapping(events.as_ptr(), into, length) }
    length
}

type Named = (&'static CStr, fn() -> *mut c_void);

/// What `wglGetProcAddress` has for shared textures.
const SHARING: [Named; 12] = [
    (c"glCreateMemoryObjectsEXT", || make_memory as *mut c_void),
    (c"glMemoryObjectParameterivEXT", || {
        set_memory as *mut c_void
    }),
    (c"glImportMemoryWin32HandleEXT", || {
        import_memory as *mut c_void
    }),
    (c"glDeleteMemoryObjectsEXT", || delete_memory as *mut c_void),
    (c"glTexStorageMem2DEXT", || storage as *mut c_void),
    (c"glGenSemaphoresEXT", || make_semaphore as *mut c_void),
    (c"glImportSemaphoreWin32HandleEXT", || {
        import_semaphore as *mut c_void
    }),
    (c"glWaitSemaphoreEXT", || wait as *mut c_void),
    (c"glDeleteSemaphoresEXT", || delete_semaphore as *mut c_void),
    (c"glFenceSync", || fence as *mut c_void),
    (c"glClientWaitSync", || ask_fence as *mut c_void),
    (c"glDeleteSync", || delete_fence as *mut c_void),
];

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetHandleInformation(handle: *mut c_void, flags: *mut u32) -> c_int;
}

fn note(event: &str) {
    let mut drawing = drawing();
    drawing.events.push_str(event);
    drawing.events.push_str("; ");
}

fn next() -> usize {
    let mut drawing = drawing();
    drawing.made = drawing.made.wrapping_add(1);
    drawing.made
}

fn is_open(handle: *mut c_void) -> bool {
    let mut flags = 0;
    unsafe { GetHandleInformation(handle, &raw mut flags) != 0 }
}

#[unsafe(no_mangle)]
extern "system" fn glGetError() -> c_uint {
    0
}

unsafe extern "system" fn make_memory(_count: c_int, into: *mut c_uint) {
    unsafe { *into = next() as c_uint }
}

unsafe extern "system" fn set_memory(_memory: c_uint, what: c_uint, value: *const c_int) {
    if (what, unsafe { *value }) != (0x9581, 1) {
        note("a wrong parameter");
    }
}

extern "system" fn import_memory(_: c_uint, bytes: u64, kind: c_uint, handle: *mut c_void) {
    let right = kind == 0x9587 && is_open(handle);
    note(&format!("memory {bytes} {right}"));
}

unsafe extern "system" fn delete_memory(_count: c_int, _: *const c_uint) {
    note("no memory");
}

extern "system" fn storage(
    _target: c_uint,
    levels: c_int,
    format: c_uint,
    width: c_int,
    height: c_int,
    _memory: c_uint,
    offset: u64,
) {
    note(&format!(
        "storage {levels} {format:x} {width} {height} {offset}"
    ));
}

unsafe extern "system" fn make_semaphore(_count: c_int, into: *mut c_uint) {
    unsafe { *into = next() as c_uint }
}

extern "system" fn import_semaphore(_: c_uint, kind: c_uint, handle: *mut c_void) {
    let right = kind == 0x9587 && is_open(handle);
    note(&format!("semaphore {right}"));
}

unsafe extern "system" fn wait(
    _semaphore: c_uint,
    buffers: c_uint,
    _: *const c_uint,
    textures: c_uint,
    texture: *const c_uint,
    layout: *const c_uint,
) {
    let (texture, layout) = unsafe { (*texture, *layout) };
    note(&format!("wait {buffers} {textures} {texture} {layout:x}"));
}

unsafe extern "system" fn delete_semaphore(_count: c_int, _: *const c_uint) {
    note("no semaphore");
}

extern "system" fn fence(_what: c_uint, _flags: c_uint) -> usize {
    note("fence");
    next()
}

extern "system" fn ask_fence(_fence: usize, _flags: c_uint, patience: u64) -> c_uint {
    if patience != 0 {
        note("a fence is waited for");
    }
    if drawing().idle { 0x911A } else { 0x911B }
}

extern "system" fn delete_fence(_fence: usize) {
    note("no fence");
}

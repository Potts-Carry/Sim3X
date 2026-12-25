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
    sampler: c_uint,
    corners: Vec<[f32; 2]>,
    shown: bool,
}

static DRAWING: Mutex<Drawing> = Mutex::new(Drawing {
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

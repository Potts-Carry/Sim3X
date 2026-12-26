//! Lent textures leave no handle open.
//!
//! Windows counts the handles of a whole program. So this is a program of its own with this one
//! test: a test beside it would open devices, and with them handles, while it counts.

#![cfg(windows)]
#![allow(unsafe_code, reason = "Windows is a C library")]

use std::ffi::c_void;

use sim_glass_shared::{SharedGpu, SharedTextures};

const SIZE: [u32; 2] = [200, 120];

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn GetProcessHandleCount(process: *mut c_void, count: *mut u32) -> i32;
    fn GetHandleInformation(handle: *mut c_void, flags: *mut u32) -> i32;
}

/// How many handles this process has open.
fn open_handles() -> u32 {
    let mut count = 0;
    // SAFETY: it takes nothing and always succeeds.
    let here = unsafe { GetCurrentProcess() };
    // SAFETY: there is room for one number.
    assert_ne!(unsafe { GetProcessHandleCount(here, &raw mut count) }, 0);
    count
}

fn is_open(handle: u64) -> bool {
    let handle = std::ptr::without_provenance_mut(handle as usize);
    let mut flags = 0;
    // SAFETY: there is room for one number, and Windows looks the handle up.
    unsafe { GetHandleInformation(handle, &raw mut flags) != 0 }
}

#[test]
fn no_handle_is_left_open() {
    let gpu = SharedGpu::open_blocking().unwrap();
    let textures = SharedTextures::new(&gpu, SIZE, 3).unwrap();
    assert_eq!(textures.view(3).map(|_| ()), None);
    let lent = textures.lent();
    assert!(lent.iter().all(|one| is_open(one.memory)));
    drop(textures);
    // The driver opens some for itself at first. Each of these leaves six if ours stay.
    let count = || (0..20).for_each(|_| drop(SharedTextures::new(&gpu, SIZE, 3).unwrap()));
    count();
    let before = open_handles();
    count();
    let more = open_handles().saturating_sub(before);
    assert!(more < 60, "{more} more handles are open");
}

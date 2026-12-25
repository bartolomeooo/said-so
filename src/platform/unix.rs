#![allow(unsafe_code)]

use std::ffi::c_int;

unsafe extern "C" {
    safe fn _exit(status: c_int) -> !;
}

pub fn leave_at_once() -> ! {
    _exit(0)
}

#![allow(unsafe_code)]

use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
};

pub fn leave_at_once() -> ! {
    std::process::exit(0)
}

pub fn use_console() {
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}

pub fn less_motion() -> bool {
    let mut animated = 1_i32;
    let place = (&raw mut animated).cast();
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, place, 0) };
    read != 0 && animated == 0
}

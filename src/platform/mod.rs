mod graphics;
pub use graphics::has_graphics;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{less_motion, request_microphone};
#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::leave_at_once;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{leave_at_once, less_motion, use_console};

#[cfg(not(target_os = "macos"))]
pub fn request_microphone(answer: impl Fn(bool) + Send + 'static) {
    answer(true);
}

#[cfg(target_os = "linux")]
pub fn less_motion() -> bool {
    false
}

#[cfg(not(windows))]
pub fn use_console() {}

pub const NAME: &str = std::env::consts::OS;

pub const MICROPHONE_HELP: &str = if cfg!(target_os = "macos") {
    "Allow Said So in System Settings, under Privacy & Security > Microphone."
} else {
    "Allow the microphone in your system settings."
};

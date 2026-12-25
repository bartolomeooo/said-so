#![allow(unsafe_code)]

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_app_kit::NSWorkspace;
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};

pub fn request_microphone(answer: impl Fn(bool) + Send + 'static) {
    let Some(audio) = (unsafe { AVMediaTypeAudio }) else { return answer(true) };
    let status = unsafe { AVCaptureDevice::authorizationStatusForMediaType(audio) };
    if status != AVAuthorizationStatus::NotDetermined {
        return answer(status == AVAuthorizationStatus::Authorized);
    }
    let handler = RcBlock::new(move |granted: Bool| answer(granted.as_bool()));
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(audio, &handler) };
}

pub fn less_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

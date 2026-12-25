#![allow(unsafe_code)]

use whisper_rs::whisper_rs_sys::{
    ggml_backend_dev_by_type, ggml_backend_dev_type_GGML_BACKEND_DEVICE_TYPE_GPU as CARD,
    ggml_backend_dev_type_GGML_BACKEND_DEVICE_TYPE_IGPU as BUILT_IN,
};

pub fn has_graphics() -> bool {
    [CARD, BUILT_IN].into_iter().any(|kind| !unsafe { ggml_backend_dev_by_type(kind) }.is_null())
}

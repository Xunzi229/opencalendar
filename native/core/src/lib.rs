mod calendar;
mod holidays;
mod lunar;
mod settings;
mod subscriptions;
pub mod updater;

pub use calendar::{month, Day, Month};
pub use settings::Request;
use std::ffi::{c_char, CStr, CString};
use std::ptr;

/// # Safety
/// The input must be a live, NUL-terminated UTF-8 JSON string for the duration of this call.
#[no_mangle]
pub unsafe extern "C" fn oc_month(json: *const c_char) -> *mut c_char {
    if json.is_null() {
        return ptr::null_mut();
    }
    let Some(model) = serde_json::from_slice::<Request>(CStr::from_ptr(json).to_bytes())
        .ok()
        .and_then(|request| month(&request))
    else {
        return ptr::null_mut();
    };
    CString::new(serde_json::to_vec(&model).unwrap())
        .unwrap()
        .into_raw()
}

/// # Safety
/// Pass only an unmodified pointer from oc_month, at most once, or NULL.
#[no_mangle]
pub unsafe extern "C" fn oc_free(result: *mut c_char) {
    if !result.is_null() {
        drop(CString::from_raw(result));
    }
}

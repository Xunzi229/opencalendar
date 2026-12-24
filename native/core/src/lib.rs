mod almanac;
mod calendar;
pub mod clock;
mod holidays;
mod lunar;
mod service;
mod settings;
mod sources;
mod subscriptions;
pub mod updater;

pub use almanac::AlmanacRecord;
pub use calendar::{month, Day, EventGroup, Month, MonthEvent};
pub use holidays::HolidayOption;
pub use service::service;
pub use settings::Request;
pub use sources::Info as SubscriptionInfo;
use std::ffi::{c_char, CStr, CString};
use std::ptr;

/// # Safety
/// The input must be a live, NUL-terminated UTF-8 JSON string for the duration of this call.
#[no_mangle]
pub unsafe extern "C" fn oc_month(json: *const c_char) -> *mut c_char {
    respond(json, |text| {
        let request = serde_json::from_str(text).ok()?;
        serde_json::to_string(&month(&request)?).ok()
    })
}

/// # Safety
/// The input must be a live, NUL-terminated UTF-8 JSON string for the duration of this call.
#[no_mangle]
pub unsafe extern "C" fn oc_service(json: *const c_char) -> *mut c_char {
    respond(json, |text| Some(service(text)))
}

unsafe fn respond(json: *const c_char, run: impl FnOnce(&str) -> Option<String>) -> *mut c_char {
    if json.is_null() {
        return ptr::null_mut();
    }
    CStr::from_ptr(json)
        .to_str()
        .ok()
        .and_then(run)
        .and_then(|text| CString::new(text).ok())
        .map_or(ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// Pass only an unmodified pointer from oc_month or oc_service, at most once, or NULL.
#[no_mangle]
pub unsafe extern "C" fn oc_free(result: *mut c_char) {
    if !result.is_null() {
        drop(CString::from_raw(result));
    }
}

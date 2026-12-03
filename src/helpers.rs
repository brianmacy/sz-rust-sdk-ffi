//! Marshaling helpers between Rust strings and the Senzing C ABI.
//!
//! The engine allocates response buffers; ownership transfers to the caller, who frees via
//! `SzHelper_free` (NOT libc `free` — they may use different allocators / CRT heaps on Windows).
//!
//! These are intentionally raw (no error-type wrapping) so each consumer can layer its own error
//! conversion on top without this crate depending on either consumer's error type.

use crate::bindings::{SzError_getCategories, SzError_getCategory, SzHelper_free};
use crate::logging::SzLogRecord;
use std::ffi::{CStr, CString, NulError, c_char, c_void};

/// Borrow a `&str` as a C string for an FFI call. Errors only on an interior NUL.
pub fn str_to_c_string(s: &str) -> Result<CString, NulError> {
    CString::new(s)
}

/// Free an engine-allocated C string.
///
/// # Safety
/// `ptr` must be null or a pointer returned by a Senzing `_helper`/engine function.
#[inline]
pub unsafe fn sz_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe { SzHelper_free(ptr as *mut c_void) };
    }
}

/// Convert an engine-allocated C string to a Rust `String` WITHOUT freeing it. Non-UTF-8 bytes are
/// hex-encoded (matching the SDKs' historical behavior).
///
/// # Safety
/// `ptr` must be null or a valid null-terminated C string.
pub unsafe fn c_str_to_string_borrowed(ptr: *mut c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let cstr = unsafe { CStr::from_ptr(ptr) };
    match cstr.to_str() {
        Ok(s) => s.to_string(),
        Err(_) => hex::encode(cstr.to_bytes()),
    }
}

/// Take ownership of an engine-allocated C string, convert to a Rust `String`, and free it with
/// `SzHelper_free`. Non-UTF-8 bytes are hex-encoded (matching the SDKs' historical behavior).
///
/// # Safety
/// `ptr` must be null or a valid engine-allocated null-terminated C string.
pub unsafe fn c_str_to_string(ptr: *mut c_char) -> String {
    let s = unsafe { c_str_to_string_borrowed(ptr) };
    unsafe { sz_free(ptr) };
    s
}

/// The error category libSz names for `error_code` (`SzError_getCategory`): the exception class an SDK
/// raises, such as `"SzRetryableError"`, or `"SzError"` for a code this libSz does not know.
/// Consumers map errors by this name, so they carry no copy of the code table.
pub fn error_category(error_code: i64) -> &'static str {
    // SAFETY: SzError_getCategory is pure and thread-safe and returns a static NUL-terminated
    // string with process lifetime (libSzError.h); it needs no environment.
    unsafe { static_c_str(SzError_getCategory(error_code)) }
}

/// Every category libSz names and its parent (`SzError_getCategories`), as JSON:
/// `{"categories":[{"name":"SzError","parent":null},{"name":"SzRetryableError","parent":"SzError"},...]}`,
/// root first. A consumer that does not know a category walks up its `parent` chain to one it does.
pub fn error_categories_json() -> &'static str {
    // SAFETY: as in `error_category`.
    unsafe { static_c_str(SzError_getCategories()) }
}

/// A static C string of libSz as `&'static str` ("" when null or not UTF-8, which libSz never returns).
///
/// # Safety
/// `ptr` must be null or a NUL-terminated string that lives for the rest of the process.
unsafe fn static_c_str(ptr: *const c_char) -> &'static str {
    if ptr.is_null() {
        return "";
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
}

/// The session a log record was logged for (v5), or `None` for a process-level line.
///
/// `SzLogRecord.session` is appended to the record, and `size` is the record size libSz was
/// compiled with. A libSz built before the field existed hands over a shorter record, so the field
/// is read only when `size` covers it (C: `SZ_LOG_RECORD_HAS_SESSION`). Reads go through the raw
/// pointer, never a `&SzLogRecord`, because a shorter record is not a whole `SzLogRecord`.
///
/// A null `record` returns `None`.
///
/// # Safety
/// `record` must be null or point to a live record whose first `record.size` bytes are readable
/// (as handed to a logging callback). The returned `CStr` borrows native memory that is valid only for the
/// duration of that callback: the caller picks `'a` and must not let it outlive the call.
pub unsafe fn log_record_session<'a>(record: *const SzLogRecord) -> Option<&'a CStr> {
    if record.is_null() {
        return None;
    }
    let end = std::mem::offset_of!(SzLogRecord, session) + std::mem::size_of::<*const c_char>();
    let size = unsafe { std::ptr::addr_of!((*record).size).read() };
    if size < end {
        return None;
    }
    let session = unsafe { std::ptr::addr_of!((*record).session).read() };
    if session.is_null() {
        return None;
    }
    Some(unsafe { CStr::from_ptr(session) })
}

#[cfg(test)]
mod tests {
    use super::*;

    // These tests deliberately exercise only the non-freeing paths (`str_to_c_string`,
    // `c_str_to_string_borrowed`) — this crate has no build.rs linking a real libSz, so a call
    // reaching `sz_free`/`SzHelper_free` would fail to link the test binary. `sz_free`/
    // `c_str_to_string` are exercised by consumers that DO link libSz (senzing-sys, sz-rust-sdk).

    fn record_of_size(size: usize, session: *const c_char) -> SzLogRecord {
        SzLogRecord {
            size,
            session,
            ..Default::default()
        }
    }

    #[test]
    fn log_record_session_reads_field_when_size_covers_it() {
        let name = CString::new("repoA").unwrap();
        let rec = record_of_size(std::mem::size_of::<SzLogRecord>(), name.as_ptr());
        let got = unsafe { log_record_session(&rec) };
        assert_eq!(got, Some(c"repoA"));
    }

    #[test]
    fn log_record_session_ignores_field_beyond_a_shorter_record() {
        // A pre-v5 libSz compiles a record that ends before `session`: never read it.
        let name = CString::new("stale").unwrap();
        let short = std::mem::offset_of!(SzLogRecord, session);
        let rec = record_of_size(short, name.as_ptr());
        assert_eq!(unsafe { log_record_session(&rec) }, None);
    }

    #[test]
    fn log_record_session_null_record_is_none() {
        assert_eq!(unsafe { log_record_session(std::ptr::null()) }, None);
    }

    #[test]
    fn log_record_session_null_is_process_level() {
        let rec = record_of_size(std::mem::size_of::<SzLogRecord>(), std::ptr::null());
        assert_eq!(unsafe { log_record_session(&rec) }, None);
    }

    #[test]
    fn str_to_c_string_round_trips_ascii() {
        let cstring = str_to_c_string("hello").unwrap();
        assert_eq!(cstring.to_str().unwrap(), "hello");
    }

    #[test]
    fn str_to_c_string_rejects_interior_nul() {
        assert!(str_to_c_string("bad\0string").is_err());
    }

    #[test]
    fn c_str_to_string_borrowed_null_is_empty() {
        let s = unsafe { c_str_to_string_borrowed(std::ptr::null_mut()) };
        assert_eq!(s, "");
    }

    #[test]
    fn c_str_to_string_borrowed_valid_utf8() {
        let owned = CString::new("hello world").unwrap();
        let s = unsafe { c_str_to_string_borrowed(owned.as_ptr() as *mut c_char) };
        assert_eq!(s, "hello world");
    }

    #[test]
    fn c_str_to_string_borrowed_non_utf8_is_hex_encoded() {
        // 0xFF is never valid UTF-8 on its own.
        let owned = unsafe { CString::from_vec_unchecked(vec![0xFFu8]) };
        let s = unsafe { c_str_to_string_borrowed(owned.as_ptr() as *mut c_char) };
        assert_eq!(s, hex::encode([0xFFu8]));
    }
}

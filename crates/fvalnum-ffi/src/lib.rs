// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! C ABI of FvalNum Core: `libfvalnum`.
//!
//! Every function takes NUL-terminated UTF-8 strings and returns
//! a NUL-terminated UTF-8 JSON string (see `fvalnum_core::json`
//! for the contract) that the caller must release with
//! [`fvalnum_string_free`]. The header is `include/fvalnum.h`.

use std::ffi::{c_char, CStr, CString};

use fvalnum_core::json::{self, Fault, FaultKind};
use fvalnum_core::{validate, validate_country, Options};

/// Version of the engine, as a static NUL-terminated string.
const VERSION: &CStr = c"3.0.0";

fn into_c(text: String) -> *mut c_char {
    // The JSON writer escapes control characters, so the text
    // never holds a NUL byte.
    CString::new(text).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Reads a required string argument.
///
/// # Safety
/// `ptr` is null or a valid NUL-terminated string.
unsafe fn required<'a>(ptr: *const c_char, name: &str) -> Result<&'a str, Fault> {
    if ptr.is_null() {
        return Err(Fault::new(
            FaultKind::InvalidInput,
            format!("{name} is null"),
        ));
    }
    // SAFETY: the caller guarantees a valid NUL-terminated string.
    unsafe { CStr::from_ptr(ptr) }.to_str().map_err(|_| {
        Fault::new(
            FaultKind::InvalidInput,
            format!("{name} is not valid UTF-8"),
        )
    })
}

/// Reads the options; null means the defaults.
///
/// # Safety
/// `ptr` is null or a valid NUL-terminated string.
unsafe fn options(ptr: *const c_char) -> Result<Options, Fault> {
    if ptr.is_null() {
        return Ok(Options::default());
    }
    // SAFETY: the caller guarantees a valid NUL-terminated string.
    let text = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map_err(|_| Fault::new(FaultKind::InvalidOptions, "Options are not valid UTF-8"))?;
    json::parse_options(text)
}

/// Validates a number and detects its country and operator.
///
/// `options_json` may be null. Returns a JSON result or fault, to
/// release with [`fvalnum_string_free`].
///
/// # Safety
/// `input` and `options_json` are null or valid NUL-terminated strings.
#[no_mangle]
pub unsafe extern "C" fn fvalnum_validate(
    input: *const c_char,
    options_json: *const c_char,
) -> *mut c_char {
    // SAFETY: forwarded from the caller.
    let outcome = unsafe { required(input, "input").and_then(|i| Ok((i, options(options_json)?))) }
        .and_then(|(input, options)| validate(input, &options).map_err(Fault::from));
    into_c(json::outcome_to_json(outcome))
}

/// Validates a number of one country (`iso2`, any case).
///
/// `options_json` may be null. Returns a JSON result or fault, to
/// release with [`fvalnum_string_free`].
///
/// # Safety
/// `input`, `iso2` and `options_json` are null or valid
/// NUL-terminated strings.
#[no_mangle]
pub unsafe extern "C" fn fvalnum_validate_country(
    input: *const c_char,
    iso2: *const c_char,
    options_json: *const c_char,
) -> *mut c_char {
    // SAFETY: forwarded from the caller.
    let outcome = unsafe {
        required(input, "input")
            .and_then(|i| Ok((i, required(iso2, "iso2")?, options(options_json)?)))
    }
    .and_then(|(input, iso2, options)| {
        validate_country(input, iso2, &options).map_err(Fault::from)
    });
    into_c(json::outcome_to_json(outcome))
}

/// Lists the supported countries as a JSON array, to release with
/// [`fvalnum_string_free`].
#[no_mangle]
pub extern "C" fn fvalnum_get_supported_countries() -> *mut c_char {
    into_c(json::countries_to_json())
}

/// Version of the engine, such as `"3.0.0"`. Static: do not free it.
#[no_mangle]
pub extern "C" fn fvalnum_version() -> *const c_char {
    VERSION.as_ptr()
}

/// Releases a string returned by this library. Null is ignored.
///
/// # Safety
/// `ptr` is null or a string returned by this library and not
/// released yet.
#[no_mangle]
pub unsafe extern "C" fn fvalnum_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: the pointer comes from `CString::into_raw`.
        drop(unsafe { CString::from_raw(ptr) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(ptr: *mut c_char) -> String {
        assert!(!ptr.is_null());
        // SAFETY: a string from this library, released right after.
        let text = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_owned();
        unsafe { fvalnum_string_free(ptr) };
        text
    }

    #[test]
    fn abi() {
        let out = call(unsafe { fvalnum_validate(c"+243824708027".as_ptr(), std::ptr::null()) });
        assert!(
            out.starts_with("{\"valid\":true,\"country\":{\"iso2\":\"CD\""),
            "{out}"
        );

        let out = call(unsafe {
            fvalnum_validate_country(c"771234567".as_ptr(), c"sn".as_ptr(), c"{}".as_ptr())
        });
        assert!(out.contains("\"iso2\":\"SN\""), "{out}");

        let out = call(unsafe {
            fvalnum_validate(c"0824708027".as_ptr(), c"{\"country\":\"XX\"}".as_ptr())
        });
        assert_eq!(out, "{\"fault\":{\"kind\":\"UNSUPPORTED_COUNTRY\",\"message\":\"Unsupported country: XX\"}}");

        let out = call(unsafe { fvalnum_validate(std::ptr::null(), std::ptr::null()) });
        assert!(out.contains("INVALID_INPUT"), "{out}");

        let out = call(unsafe { fvalnum_validate(c"1".as_ptr(), c"{".as_ptr()) });
        assert!(out.contains("INVALID_OPTIONS"), "{out}");

        let out = call(fvalnum_get_supported_countries());
        assert_eq!(out.matches("\"iso2\"").count(), 26);

        // SAFETY: static string.
        assert_eq!(
            unsafe { CStr::from_ptr(fvalnum_version()) }
                .to_str()
                .unwrap(),
            env!("CARGO_PKG_VERSION")
        );
        unsafe { fvalnum_string_free(std::ptr::null_mut()) };
    }
}

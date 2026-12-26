// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! WebAssembly build of FvalNum Core, without bindgen.
//!
//! The host writes UTF-8 arguments into memory obtained from
//! [`fvalnum_alloc`], calls a function, which returns the byte
//! length of its JSON answer, then reads that many bytes at
//! [`fvalnum_output_ptr`]. The answer stays valid until the next
//! call. Arguments are released with [`fvalnum_dealloc`].

use std::cell::RefCell;

use fvalnum_core::json::{self, Fault, FaultKind};
use fvalnum_core::{validate, validate_country};

thread_local! {
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn answer(text: String) -> usize {
    OUTPUT.with(|out| {
        let mut out = out.borrow_mut();
        *out = text.into_bytes();
        out.len()
    })
}

/// Reads `len` bytes at `ptr` as UTF-8.
///
/// # Safety
/// `ptr..ptr + len` is readable (or `len` is 0).
unsafe fn text<'a>(
    ptr: *const u8,
    len: usize,
    kind: FaultKind,
    name: &str,
) -> Result<&'a str, Fault> {
    if len == 0 {
        return Ok("");
    }
    // SAFETY: guaranteed by the caller.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).map_err(|_| Fault::new(kind, format!("{name} is not valid UTF-8")))
}

/// Reserves `len` bytes for an argument.
#[no_mangle]
pub extern "C" fn fvalnum_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// Releases memory from [`fvalnum_alloc`].
///
/// # Safety
/// `ptr` comes from `fvalnum_alloc(len)` and is not released yet.
#[no_mangle]
pub unsafe extern "C" fn fvalnum_dealloc(ptr: *mut u8, len: usize) {
    // SAFETY: same allocation, same capacity.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Address of the last answer.
#[no_mangle]
pub extern "C" fn fvalnum_output_ptr() -> *const u8 {
    OUTPUT.with(|out| out.borrow().as_ptr())
}

/// Validates a number and detects its country and operator.
///
/// # Safety
/// Both ranges are readable.
#[no_mangle]
pub unsafe extern "C" fn fvalnum_validate(
    input: *const u8,
    input_len: usize,
    options: *const u8,
    options_len: usize,
) -> usize {
    // SAFETY: forwarded from the caller.
    let outcome = unsafe {
        text(input, input_len, FaultKind::InvalidInput, "input").and_then(|i| {
            Ok((
                i,
                json::parse_options(text(
                    options,
                    options_len,
                    FaultKind::InvalidOptions,
                    "options",
                )?)?,
            ))
        })
    }
    .and_then(|(input, options)| validate(input, &options).map_err(Fault::from));
    answer(json::outcome_to_json(outcome))
}

/// Validates a number of one country.
///
/// # Safety
/// The three ranges are readable.
#[no_mangle]
pub unsafe extern "C" fn fvalnum_validate_country(
    input: *const u8,
    input_len: usize,
    iso2: *const u8,
    iso2_len: usize,
    options: *const u8,
    options_len: usize,
) -> usize {
    // SAFETY: forwarded from the caller.
    let outcome = unsafe {
        text(input, input_len, FaultKind::InvalidInput, "input").and_then(|i| {
            Ok((
                i,
                text(iso2, iso2_len, FaultKind::InvalidInput, "iso2")?,
                json::parse_options(text(
                    options,
                    options_len,
                    FaultKind::InvalidOptions,
                    "options",
                )?)?,
            ))
        })
    }
    .and_then(|(input, iso2, options)| {
        validate_country(input, iso2, &options).map_err(Fault::from)
    });
    answer(json::outcome_to_json(outcome))
}

/// Lists the supported countries as a JSON array.
#[no_mangle]
pub extern "C" fn fvalnum_supported_countries() -> usize {
    answer(json::countries_to_json())
}

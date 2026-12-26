// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! FvalNum Core: validation, operator detection and formatting of
//! phone numbers of 26 African countries.
//!
//! ```
//! use fvalnum_core::{validate, Options};
//!
//! let result = validate("+243 82 470 8027", &Options::default()).unwrap();
//! assert!(result.valid);
//! assert_eq!(result.country.unwrap().iso2, "CD");
//! assert_eq!(result.operator.unwrap().name, "Vodacom");
//! assert_eq!(result.number.unwrap().e164, "+243824708027");
//! ```
//!
//! The crate is `no_std` and only needs `alloc`.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod engine;
pub mod json;
mod normalize;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

pub use fvalnum_data::{Country, CountryInfo, LineType, COUNTRIES, DETECTION_TIERS};

pub use engine::validate_with_country;

/// Why a number is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// Nothing to validate.
    EmptyInput,
    /// Something other than digits, `+`, spaces, dots, dashes
    /// or parentheses.
    InvalidCharacters,
    /// The country code is missing (strict mode) or not supported.
    InvalidCountryCode,
    /// Fewer digits than the national length.
    TooShort,
    /// More digits than the national length.
    TooLong,
    /// No operator uses these first digits (or the trunk prefix
    /// was written after the country code).
    InvalidPrefix,
    /// The length is wrong. Reserved by the contract.
    InvalidLength,
}

impl ErrorCode {
    /// The code used in the JSON contract, such as `"TOO_SHORT"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorCode::EmptyInput => "EMPTY_INPUT",
            ErrorCode::InvalidCharacters => "INVALID_CHARACTERS",
            ErrorCode::InvalidCountryCode => "INVALID_COUNTRY_CODE",
            ErrorCode::TooShort => "TOO_SHORT",
            ErrorCode::TooLong => "TOO_LONG",
            ErrorCode::InvalidPrefix => "INVALID_PREFIX",
            ErrorCode::InvalidLength => "INVALID_LENGTH",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Operator a number belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Operator {
    /// Name of the operator, such as `"Vodacom"`.
    pub name: &'static str,
    /// The range prefix that matched, such as `"82"`.
    pub prefix: &'static str,
}

/// The number written in its three usual forms.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NumberInfo {
    /// National display, such as `"082 470 8027"`.
    pub national: String,
    /// International display, such as `"+243 824 708 027"`.
    pub international: String,
    /// E.164 form, such as `"+243824708027"`.
    pub e164: String,
}

/// Result of a validation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ValidationResult {
    /// Whether the number is valid.
    pub valid: bool,
    /// Country the number was checked against.
    pub country: Option<CountryInfo>,
    /// Operator of a valid number.
    pub operator: Option<Operator>,
    /// Forms of the number: set when it is valid, and also when
    /// only its prefix is unknown.
    pub number: Option<NumberInfo>,
    /// Line type of a valid number.
    pub line_type: Option<LineType>,
    /// Why the number is invalid.
    pub error: Option<ErrorCode>,
}

/// Validation options.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Options {
    /// Read a leading `00` as `+`. Default: `true`.
    pub accept_00_prefix: bool,
    /// Require the country code. Default: `false`.
    pub strict: bool,
    /// Only accept numbers of this country (ISO code, any case).
    /// An empty string is ignored.
    pub country: Option<String>,
    /// Country tried first for national numbers. `None` means `"CD"`.
    pub default_country: Option<String>,
    /// Countries considered by auto-detection. `None` or an empty
    /// list means every supported country.
    pub countries: Option<Vec<String>>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            accept_00_prefix: true,
            strict: false,
            country: None,
            default_country: None,
            countries: None,
        }
    }
}

/// A country code that FvalNum does not support.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnsupportedCountry {
    /// The code as it was given.
    pub code: String,
}

impl fmt::Display for UnsupportedCountry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Unsupported country: {}", self.code)
    }
}

impl core::error::Error for UnsupportedCountry {}

/// Finds a supported country by its ISO code, in any case.
pub fn country(code: &str) -> Result<&'static Country, UnsupportedCountry> {
    let upper = code.to_uppercase();
    COUNTRIES
        .iter()
        .copied()
        .find(|c| c.info.iso2 == upper)
        .ok_or_else(|| UnsupportedCountry {
            code: String::from(code),
        })
}

/// Every supported country, in the historical order.
pub fn supported_countries() -> impl ExactSizeIterator<Item = &'static CountryInfo> {
    COUNTRIES.iter().map(|c| &c.info)
}

/// Validates a number of one given country (`iso2`, any case).
pub fn validate_country(
    input: &str,
    iso2: &str,
    options: &Options,
) -> Result<ValidationResult, UnsupportedCountry> {
    Ok(validate_with_country(input, country(iso2)?, options))
}

/// Validates a number and detects its country and operator.
///
/// The only error is an unsupported country in the options.
pub fn validate(input: &str, options: &Options) -> Result<ValidationResult, UnsupportedCountry> {
    if let Some(code) = options.country.as_deref().filter(|c| !c.is_empty()) {
        return validate_country(input, code, options);
    }

    let candidates = candidates(options)?;
    let (primary, others) = (candidates[0], &candidates[1..]);
    let normalized = normalize::normalize(input, options.accept_00_prefix);

    // 1. A country code was written: it decides the country.
    if !normalized.value.is_empty() && normalized.international {
        let digits = &normalized.value[1..];
        return Ok(
            match candidates
                .iter()
                .find(|c| digits.starts_with(c.info.dial_code))
            {
                Some(definition) => validate_with_country(input, definition, options),
                None => ValidationResult {
                    valid: false,
                    country: None,
                    operator: None,
                    number: None,
                    line_type: None,
                    error: Some(ErrorCode::InvalidCountryCode),
                },
            },
        );
    }

    // 2. The preferred country.
    let primary_result = validate_with_country(input, primary, options);
    if primary_result.valid || normalized.value.is_empty() {
        return Ok(primary_result);
    }

    // 3. A country code written without "+" or "00".
    for definition in others {
        let dial = definition.info.dial_code;
        if normalized.value.starts_with(dial)
            && normalized.value.len() == dial.len() + definition.national_length
        {
            let result = validate_with_country(input, definition, options);
            if result.valid {
                return Ok(result);
            }
        }
    }

    // 4. A national number of another country, one tier at a time.
    if !options.strict {
        for tier in DETECTION_TIERS {
            let mut found = None;
            let mut count = 0;
            for definition in others.iter().filter(|c| tier.contains(&c.info.iso2)) {
                let result = validate_with_country(input, definition, options);
                if result.valid {
                    count += 1;
                    found.get_or_insert(result);
                }
            }
            match count {
                0 => continue,
                1 => return Ok(found.expect("one match")),
                _ => break,
            }
        }
    }

    Ok(primary_result)
}

/// Allowed countries, the preferred one first when it is allowed.
fn candidates(options: &Options) -> Result<Vec<&'static Country>, UnsupportedCountry> {
    let allowed = match options.countries.as_deref() {
        Some(codes) if !codes.is_empty() => codes
            .iter()
            .map(|code| country(code))
            .collect::<Result<Vec<_>, _>>()?,
        _ => COUNTRIES.to_vec(),
    };
    let preferred = country(options.default_country.as_deref().unwrap_or("CD"))?;

    if !allowed.iter().any(|c| c.info.iso2 == preferred.info.iso2) {
        return Ok(allowed);
    }
    let mut ordered = Vec::with_capacity(allowed.len());
    ordered.push(preferred);
    ordered.extend(
        allowed
            .into_iter()
            .filter(|c| c.info.iso2 != preferred.info.iso2),
    );
    Ok(ordered)
}

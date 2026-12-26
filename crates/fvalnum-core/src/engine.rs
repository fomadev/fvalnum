// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Validation of a number against one country.

use alloc::format;
use alloc::string::String;

use fvalnum_data::{Country, CountryInfo, Range};

use crate::normalize::normalize;
use crate::{ErrorCode, NumberInfo, Operator, Options, ValidationResult};

fn failure(country: CountryInfo, error: ErrorCode, number: Option<NumberInfo>) -> ValidationResult {
    ValidationResult {
        valid: false,
        country: Some(country),
        operator: None,
        number,
        line_type: None,
        error: Some(error),
    }
}

/// Digits split into groups joined by spaces; what is left after
/// the last group forms one more group.
fn format_groups(digits: &str, groups: &[usize]) -> String {
    let mut out = String::with_capacity(digits.len() + groups.len());
    let mut index = 0;
    for &size in groups {
        if index >= digits.len() {
            break;
        }
        let end = (index + size).min(digits.len());
        if index > 0 {
            out.push(' ');
        }
        out.push_str(&digits[index..end]);
        index = end;
    }
    if index < digits.len() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(&digits[index..]);
    }
    out
}

fn international(country: &Country, national: &str) -> String {
    format!(
        "+{} {}",
        country.info.dial_code,
        format_groups(national, country.format.international_groups)
    )
}

/// The matching range with the longest prefix (the first one
/// listed when two have the same length).
fn find_range<'a>(national: &str, ranges: &'a [Range]) -> Option<&'a Range> {
    let mut best: Option<&Range> = None;
    for range in ranges {
        if range.contains(national) && best.is_none_or(|b| range.prefix.len() > b.prefix.len()) {
            best = Some(range);
        }
    }
    best
}

/// Validates a number against one country, without detection.
pub fn validate_with_country(
    input: &str,
    country: &Country,
    options: &Options,
) -> ValidationResult {
    let info = country.info;
    let dial = info.dial_code;
    let normalized = normalize(input, options.accept_00_prefix);
    let value = normalized.value.as_str();

    if value.is_empty() {
        return failure(info, ErrorCode::EmptyInput, None);
    }

    if options.strict && !(value.strip_prefix('+').unwrap_or(value).starts_with(dial)) {
        return failure(info, ErrorCode::InvalidCountryCode, None);
    }

    // Country code.
    let (is_international, mut national) = match value.strip_prefix('+') {
        Some(digits) => match digits.strip_prefix(dial) {
            Some(rest) => (true, rest),
            None => return failure(info, ErrorCode::InvalidCountryCode, None),
        },
        None => match value.strip_prefix(dial) {
            Some(rest) => (true, rest),
            None => (false, value),
        },
    };

    // Trunk prefix: dialed inside the country, never after the
    // country code.
    if let Some(rest) = country
        .trunk_prefix
        .and_then(|trunk| national.strip_prefix(trunk))
    {
        if is_international {
            return failure(info, ErrorCode::InvalidPrefix, None);
        }
        national = rest;
    }

    // Characters and length.
    if national.is_empty() {
        return failure(info, ErrorCode::EmptyInput, None);
    }
    if !national.bytes().all(|b| b.is_ascii_digit()) {
        return failure(info, ErrorCode::InvalidCharacters, None);
    }
    if national.len() < country.national_length {
        return failure(info, ErrorCode::TooShort, None);
    }
    if national.len() > country.national_length {
        return failure(info, ErrorCode::TooLong, None);
    }

    let e164 = format!("+{dial}{national}");

    let Some(range) = find_range(national, country.ranges) else {
        return failure(
            info,
            ErrorCode::InvalidPrefix,
            Some(NumberInfo {
                national: String::from(national),
                international: international(country, national),
                e164,
            }),
        );
    };

    ValidationResult {
        valid: true,
        country: Some(info),
        operator: Some(Operator {
            name: range.operator,
            prefix: range.prefix,
        }),
        number: Some(NumberInfo {
            national: format!(
                "{}{}",
                country.format.national_prefix,
                format_groups(national, country.format.national_groups)
            ),
            international: international(country, national),
            e164,
        }),
        line_type: Some(range.line_type),
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::format_groups;

    #[test]
    fn groups() {
        assert_eq!(format_groups("824708027", &[3, 3, 3]), "824 708 027");
        assert_eq!(format_groups("824708027", &[2, 3]), "82 470 8027");
        assert_eq!(format_groups("82", &[3, 3]), "82");
        assert_eq!(format_groups("", &[3]), "");
    }
}

// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Equatorial Guinea (`GQ`, +240).

use crate::{Country, CountryInfo, Format, Range};

/// Complete numbers of the fixed plan that a prefix alone cannot describe.
///
/// Same set as the ValiNum 2.3.0 rule `/^(?:33[0-24-9]\d[46]\d{4}|3(?:33|5\d)\d[7-9]\d{4})$/`:
/// a digit is itself, `X` is any digit, `[...]` is a digit class.
const GQ_FIXED_PLAN: &[&str] = &["33[0-24-9]X[46]XXXX", "333X[7-9]XXXX", "35XX[7-9]XXXX"];

/// Numbering plan of Equatorial Guinea.
pub const GQ: Country = Country {
    info: CountryInfo {
        iso2: "GQ",
        dial_code: "240",
        name: "Equatorial Guinea",
    },
    national_length: 9,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[3, 3, 3],
        international_groups: &[3, 3, 3],
    },
    ranges: &[
        // Mobile
        Range::mobile("222", "GETESA"),
        Range::mobile("55", "Muni"),
        // Fixed
        Range::fixed_matching("3", "GETESA", GQ_FIXED_PLAN),
    ],
};

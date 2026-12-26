// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Burkina Faso (`BF`, +226).

use crate::{Country, CountryInfo, Format, Range};

/// Complete numbers of the fixed plan that a prefix alone cannot describe.
///
/// Same set as the ValiNum 2.3.0 rule `/^2(?:0(?:49|5[23]|6[5-7]|9[016-9])|4(?:4[569]|5[4-6]|6[5-7]|7[0179])|5(?:[34]\d|50|6[5-8]))\d{4}$/`:
/// a digit is itself, `X` is any digit, `[...]` is a digit class.
const BF_FIXED_PLAN: &[&str] = &[
    "2049XXXX",
    "205[23]XXXX",
    "206[5-7]XXXX",
    "209[016-9]XXXX",
    "244[569]XXXX",
    "245[4-6]XXXX",
    "246[5-7]XXXX",
    "247[0179]XXXX",
    "25[34]XXXXX",
    "2550XXXX",
    "256[5-8]XXXX",
];

/// Numbering plan of Burkina Faso.
pub const BF: Country = Country {
    info: CountryInfo {
        iso2: "BF",
        dial_code: "226",
        name: "Burkina Faso",
    },
    national_length: 8,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[2, 2, 2, 2],
        international_groups: &[2, 2, 2, 2],
    },
    ranges: &[
        // Mobile
        Range::mobile("04", "Orange"),
        Range::mobile("05", "Orange"),
        Range::mobile("06", "Orange"),
        Range::mobile("07", "Orange"),
        Range::mobile("44", "Orange"),
        Range::mobile("45", "Orange"),
        Range::mobile("46", "Orange"),
        Range::mobile("54", "Orange"),
        Range::mobile("55", "Orange"),
        Range::mobile("56", "Orange"),
        Range::mobile("57", "Orange"),
        Range::mobile("64", "Orange"),
        Range::mobile("65", "Orange"),
        Range::mobile("66", "Orange"),
        Range::mobile("67", "Orange"),
        Range::mobile("74", "Orange"),
        Range::mobile("75", "Orange"),
        Range::mobile("76", "Orange"),
        Range::mobile("77", "Orange"),
        Range::mobile("01", "Moov Africa"),
        Range::mobile("02", "Moov Africa"),
        Range::mobile("03", "Moov Africa"),
        Range::mobile("50", "Moov Africa"),
        Range::mobile("51", "Moov Africa"),
        Range::mobile("52", "Moov Africa"),
        Range::mobile("53", "Moov Africa"),
        Range::mobile("60", "Moov Africa"),
        Range::mobile("61", "Moov Africa"),
        Range::mobile("62", "Moov Africa"),
        Range::mobile("63", "Moov Africa"),
        Range::mobile("70", "Moov Africa"),
        Range::mobile("71", "Moov Africa"),
        Range::mobile("72", "Moov Africa"),
        Range::mobile("73", "Moov Africa"),
        Range::mobile("58", "Telecel Faso"),
        Range::mobile("68", "Telecel Faso"),
        Range::mobile("69", "Telecel Faso"),
        Range::mobile("78", "Telecel Faso"),
        Range::mobile("79", "Telecel Faso"),
        // Fixed
        Range::fixed_matching("2", "Moov Africa", BF_FIXED_PLAN),
    ],
};

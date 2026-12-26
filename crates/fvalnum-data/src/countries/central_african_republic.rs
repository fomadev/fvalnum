// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Central African Republic (`CF`, +236).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Central African Republic.
pub const CF: Country = Country {
    info: CountryInfo {
        iso2: "CF",
        dial_code: "236",
        name: "Central African Republic",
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
        Range::mobile("72", "Orange"),
        Range::mobile("73", "Orange"),
        Range::mobile("74", "Orange"),
        Range::mobile("75", "Telecel"),
        Range::mobile("76", "Telecel"),
        Range::mobile("70", "Moov Africa"),
        // Fixed
        Range::fixed("21", "Socatel"),
        Range::fixed("22", "Socatel"),
    ],
};

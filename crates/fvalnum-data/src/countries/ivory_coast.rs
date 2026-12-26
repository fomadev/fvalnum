// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Côte d'Ivoire (`CI`, +225).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Côte d'Ivoire.
pub const CI: Country = Country {
    info: CountryInfo {
        iso2: "CI",
        dial_code: "225",
        name: "Côte d'Ivoire",
    },
    national_length: 10,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[2, 2, 2, 2, 2],
        international_groups: &[2, 2, 2, 2, 2],
    },
    ranges: &[
        // Mobile
        Range::mobile("01", "Moov"),
        Range::mobile("05", "MTN"),
        Range::mobile("07", "Orange"),
        // Fixed
        Range::fixed("21", "Moov"),
        Range::fixed("25", "MTN"),
        Range::fixed("27202", "Orange"),
        Range::fixed("27203", "Orange"),
        Range::fixed("27212", "Orange"),
        Range::fixed("27213", "Orange"),
        Range::fixed("27215", "Orange"),
        Range::fixed("27217", "Orange"),
        Range::fixed("27222", "Orange"),
        Range::fixed("27224", "Orange"),
        Range::fixed("27225", "Orange"),
        Range::fixed("27234", "Orange"),
        Range::fixed("27235", "Orange"),
        Range::fixed("27243", "Orange"),
        Range::fixed("27244", "Orange"),
        Range::fixed("27245", "Orange"),
        Range::fixed("27306", "Orange"),
        Range::fixed("27316", "Orange"),
        Range::fixed("27319", "Orange"),
        Range::fixed("27327", "Orange"),
        Range::fixed("27337", "Orange"),
        Range::fixed("27347", "Orange"),
        Range::fixed("27357", "Orange"),
        Range::fixed("27367", "Orange"),
    ],
};

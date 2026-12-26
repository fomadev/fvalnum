// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Zimbabwe (`ZW`, +263).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Zimbabwe.
pub const ZW: Country = Country {
    info: CountryInfo {
        iso2: "ZW",
        dial_code: "263",
        name: "Zimbabwe",
    },
    national_length: 9,
    trunk_prefix: Some("0"),
    format: Format {
        national_prefix: "0",
        national_groups: &[2, 3, 4],
        international_groups: &[2, 3, 4],
    },
    ranges: &[
        // Mobile
        Range::mobile("71", "NetOne"),
        Range::mobile("72", "NetOne"),
        Range::mobile("73", "Telecel"),
        Range::mobile("77", "Econet"),
        Range::mobile("78", "Econet"),
    ],
};

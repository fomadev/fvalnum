// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Rwanda (`RW`, +250).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Rwanda.
pub const RW: Country = Country {
    info: CountryInfo {
        iso2: "RW",
        dial_code: "250",
        name: "Rwanda",
    },
    national_length: 9,
    trunk_prefix: Some("0"),
    format: Format {
        national_prefix: "0",
        national_groups: &[3, 3, 3],
        international_groups: &[3, 3, 3],
    },
    ranges: &[
        // Mobile
        Range::mobile("78", "MTN"),
        Range::mobile("79", "MTN"),
        Range::mobile("72", "Airtel"),
        Range::mobile("73", "Airtel"),
        Range::mobile("77", "KTRN"),
    ],
};

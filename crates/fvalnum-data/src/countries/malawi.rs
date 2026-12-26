// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Malawi (`MW`, +265).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Malawi.
pub const MW: Country = Country {
    info: CountryInfo {
        iso2: "MW",
        dial_code: "265",
        name: "Malawi",
    },
    national_length: 9,
    trunk_prefix: Some("0"),
    format: Format {
        national_prefix: "0",
        national_groups: &[3, 2, 2, 2],
        international_groups: &[3, 2, 2, 2],
    },
    ranges: &[
        // Mobile
        Range::mobile("98", "Airtel"),
        Range::mobile("99", "Airtel"),
        Range::mobile("88", "TNM"),
        Range::mobile("89", "TNM"),
    ],
};

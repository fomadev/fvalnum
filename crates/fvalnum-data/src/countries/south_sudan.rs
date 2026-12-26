// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! South Sudan (`SS`, +211).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of South Sudan.
pub const SS: Country = Country {
    info: CountryInfo {
        iso2: "SS",
        dial_code: "211",
        name: "South Sudan",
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
        Range::mobile("91", "Zain"),
        Range::mobile("92", "MTN"),
        Range::mobile("98", "Digitel"),
    ],
};

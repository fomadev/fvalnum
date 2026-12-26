// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Namibia (`NA`, +264).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Namibia.
pub const NA: Country = Country {
    info: CountryInfo {
        iso2: "NA",
        dial_code: "264",
        name: "Namibia",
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
        Range::mobile("81", "MTC"),
        Range::mobile("85", "TN Mobile"),
        Range::mobile("60", "Telecom Namibia"),
        Range::mobile("82", "Telecom Namibia"),
    ],
};

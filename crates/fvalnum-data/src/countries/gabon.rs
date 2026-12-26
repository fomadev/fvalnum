// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Gabon (`GA`, +241).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Gabon.
pub const GA: Country = Country {
    info: CountryInfo {
        iso2: "GA",
        dial_code: "241",
        name: "Gabon",
    },
    national_length: 8,
    trunk_prefix: Some("0"),
    format: Format {
        national_prefix: "0",
        national_groups: &[2, 2, 2, 2],
        international_groups: &[2, 2, 2, 2],
    },
    ranges: &[
        // Mobile
        Range::mobile("74", "Airtel"),
        Range::mobile("76", "Airtel"),
        Range::mobile("77", "Airtel"),
        Range::mobile("600", "Moov Africa"),
        Range::mobile("601", "Moov Africa"),
        Range::mobile("602", "Moov Africa"),
        Range::mobile("603", "Moov Africa"),
        Range::mobile("604", "Moov Africa"),
        Range::mobile("610", "Moov Africa"),
        Range::mobile("62", "Moov Africa"),
        Range::mobile("65", "Moov Africa"),
        Range::mobile("66", "Moov Africa"),
        // Fixed
        Range::fixed("11", "Moov Africa"),
    ],
};

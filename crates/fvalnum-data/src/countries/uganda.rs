// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Uganda (`UG`, +256).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Uganda.
pub const UG: Country = Country {
    info: CountryInfo {
        iso2: "UG",
        dial_code: "256",
        name: "Uganda",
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
        Range::mobile("76", "MTN"),
        Range::mobile("77", "MTN"),
        Range::mobile("78", "MTN"),
        Range::mobile("790", "MTN"),
        Range::mobile("791", "MTN"),
        Range::mobile("792", "MTN"),
        Range::mobile("793", "MTN"),
        Range::mobile("794", "MTN"),
        Range::mobile("795", "MTN"),
        Range::mobile("724", "MTN"),
        Range::mobile("737", "MTN"),
        Range::mobile("70", "Airtel"),
        Range::mobile("74", "Airtel"),
        Range::mobile("75", "Airtel"),
        Range::mobile("730", "Airtel"),
        Range::mobile("731", "Airtel"),
        Range::mobile("732", "Airtel"),
        Range::mobile("71", "UTL"),
        Range::mobile("721", "Lycamobile"),
        Range::mobile("726", "Lycamobile"),
        Range::mobile("727", "Lycamobile"),
        Range::mobile("7280", "Talkio"),
    ],
};

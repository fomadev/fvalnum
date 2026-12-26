// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Ghana (`GH`, +233).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Ghana.
pub const GH: Country = Country {
    info: CountryInfo {
        iso2: "GH",
        dial_code: "233",
        name: "Ghana",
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
        Range::mobile("24", "MTN"),
        Range::mobile("256", "MTN"),
        Range::mobile("257", "MTN"),
        Range::mobile("53", "MTN"),
        Range::mobile("54", "MTN"),
        Range::mobile("55", "MTN"),
        Range::mobile("591", "MTN"),
        Range::mobile("592", "MTN"),
        Range::mobile("593", "MTN"),
        Range::mobile("594", "MTN"),
        Range::mobile("595", "MTN"),
        Range::mobile("596", "MTN"),
        Range::mobile("597", "MTN"),
        Range::mobile("598", "MTN"),
        Range::mobile("599", "MTN"),
        Range::mobile("20", "Telecel"),
        Range::mobile("50", "Telecel"),
        Range::mobile("23", "AT"),
        Range::mobile("26", "AT"),
        Range::mobile("27", "AT"),
        Range::mobile("56", "AT"),
        Range::mobile("57", "AT"),
    ],
};

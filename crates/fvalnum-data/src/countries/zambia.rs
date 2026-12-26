// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Zambia (`ZM`, +260).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Zambia.
pub const ZM: Country = Country {
    info: CountryInfo {
        iso2: "ZM",
        dial_code: "260",
        name: "Zambia",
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
        Range::mobile("97", "Airtel"),
        Range::mobile("77", "Airtel"),
        Range::mobile("57", "Airtel"),
        Range::mobile("96", "MTN"),
        Range::mobile("76", "MTN"),
        Range::mobile("56", "MTN"),
        Range::mobile("95", "Zamtel"),
        Range::mobile("75", "Zamtel"),
        Range::mobile("55", "Zamtel"),
        Range::mobile("98", "Zedmobile"),
        // Fixed
        Range::fixed("211", "Zamtel"),
        Range::fixed("212", "Zamtel"),
        Range::fixed("213", "Zamtel"),
        Range::fixed("214", "Zamtel"),
        Range::fixed("215", "Zamtel"),
        Range::fixed("216", "Zamtel"),
        Range::fixed("217", "Zamtel"),
        Range::fixed("218", "Zamtel"),
    ],
};

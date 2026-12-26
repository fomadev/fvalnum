// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Democratic Republic of the Congo (`CD`, +243).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Democratic Republic of the Congo.
pub const CD: Country = Country {
    info: CountryInfo {
        iso2: "CD",
        dial_code: "243",
        name: "Democratic Republic of the Congo",
    },
    national_length: 9,
    trunk_prefix: Some("0"),
    format: Format {
        national_prefix: "0",
        national_groups: &[2, 3, 4],
        international_groups: &[3, 3, 3],
    },
    ranges: &[
        // Mobile
        Range::mobile("81", "Vodacom"),
        Range::mobile("82", "Vodacom"),
        Range::mobile("83", "Vodacom"),
        Range::mobile("86", "Vodacom"),
        Range::mobile("80", "Orange"),
        Range::mobile("84", "Orange"),
        Range::mobile("85", "Orange"),
        Range::mobile("89", "Orange"),
        Range::mobile("90", "Africell"),
        Range::mobile("91", "Africell"),
        Range::mobile("97", "Airtel"),
        Range::mobile("98", "Airtel"),
        Range::mobile("99", "Airtel"),
    ],
};

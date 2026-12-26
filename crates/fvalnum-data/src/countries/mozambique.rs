// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Mozambique (`MZ`, +258).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Mozambique.
pub const MZ: Country = Country {
    info: CountryInfo {
        iso2: "MZ",
        dial_code: "258",
        name: "Mozambique",
    },
    national_length: 9,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[2, 3, 4],
        international_groups: &[2, 3, 4],
    },
    ranges: &[
        // Mobile
        Range::mobile("82", "Tmcel"),
        Range::mobile("83", "Tmcel"),
        Range::mobile("84", "Vodacom"),
        Range::mobile("85", "Vodacom"),
        Range::mobile("86", "Movitel"),
        Range::mobile("87", "Movitel"),
    ],
};

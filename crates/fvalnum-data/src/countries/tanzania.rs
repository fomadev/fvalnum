// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Tanzania (`TZ`, +255).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Tanzania.
pub const TZ: Country = Country {
    info: CountryInfo {
        iso2: "TZ",
        dial_code: "255",
        name: "Tanzania",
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
        Range::mobile("72", "Vodacom"),
        Range::mobile("74", "Vodacom"),
        Range::mobile("75", "Vodacom"),
        Range::mobile("76", "Vodacom"),
        Range::mobile("79", "Vodacom"),
        Range::mobile("60", "Airtel"),
        Range::mobile("66", "Airtel"),
        Range::mobile("68", "Airtel"),
        Range::mobile("69", "Airtel"),
        Range::mobile("78", "Airtel"),
        Range::mobile("65", "Yas"),
        Range::mobile("67", "Yas"),
        Range::mobile("70", "Yas"),
        Range::mobile("71", "Yas"),
        Range::mobile("77", "Yas"),
        Range::mobile("61", "Halotel"),
        Range::mobile("62", "Halotel"),
        Range::mobile("63", "Halotel"),
        Range::mobile("73", "TTCL"),
    ],
};

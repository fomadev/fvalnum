// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Botswana (`BW`, +267).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Botswana.
pub const BW: Country = Country {
    info: CountryInfo {
        iso2: "BW",
        dial_code: "267",
        name: "Botswana",
    },
    national_length: 8,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[2, 3, 3],
        international_groups: &[2, 3, 3],
    },
    ranges: &[
        // Mobile
        Range::mobile("71", "Mascom"),
        Range::mobile("74", "Mascom"),
        Range::mobile("754", "Mascom"),
        Range::mobile("755", "Mascom"),
        Range::mobile("756", "Mascom"),
        Range::mobile("759", "Mascom"),
        Range::mobile("760", "Mascom"),
        Range::mobile("761", "Mascom"),
        Range::mobile("762", "Mascom"),
        Range::mobile("766", "Mascom"),
        Range::mobile("767", "Mascom"),
        Range::mobile("770", "Mascom"),
        Range::mobile("771", "Mascom"),
        Range::mobile("776", "Mascom"),
        Range::mobile("777", "Mascom"),
        Range::mobile("778", "Mascom"),
        Range::mobile("789", "Mascom"),
        Range::mobile("7923", "Mascom"),
        Range::mobile("7924", "Mascom"),
        Range::mobile("7925", "Mascom"),
        Range::mobile("7926", "Mascom"),
        Range::mobile("7927", "Mascom"),
        Range::mobile("72", "Orange"),
        Range::mobile("743", "Orange"),
        Range::mobile("744", "Orange"),
        Range::mobile("748", "Orange"),
        Range::mobile("750", "Orange"),
        Range::mobile("751", "Orange"),
        Range::mobile("752", "Orange"),
        Range::mobile("753", "Orange"),
        Range::mobile("757", "Orange"),
        Range::mobile("763", "Orange"),
        Range::mobile("764", "Orange"),
        Range::mobile("765", "Orange"),
        Range::mobile("769", "Orange"),
        Range::mobile("773", "Orange"),
        Range::mobile("774", "Orange"),
        Range::mobile("775", "Orange"),
        Range::mobile("779", "Orange"),
        Range::mobile("78", "Orange"),
        Range::mobile("790", "Orange"),
        Range::mobile("7920", "Orange"),
        Range::mobile("7922", "Orange"),
        Range::mobile("793", "Orange"),
        Range::mobile("73", "BTC"),
        Range::mobile("749", "BTC"),
        Range::mobile("758", "BTC"),
        Range::mobile("768", "BTC"),
        Range::mobile("772", "BTC"),
        Range::mobile("7921", "BTC"),
    ],
};

// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Senegal (`SN`, +221).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Senegal.
pub const SN: Country = Country {
    info: CountryInfo {
        iso2: "SN",
        dial_code: "221",
        name: "Senegal",
    },
    national_length: 9,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[2, 3, 2, 2],
        international_groups: &[2, 3, 2, 2],
    },
    ranges: &[
        // Mobile
        Range::mobile("71", "Orange"),
        Range::mobile("77", "Orange"),
        Range::mobile("78", "Orange"),
        Range::mobile("76", "Yas"),
        Range::mobile("70", "Expresso"),
        Range::mobile("75", "Promobile"),
        Range::mobile("721", "Hayo"),
        Range::mobile("790", "ADIE"),
        // Fixed
        Range::fixed("338", "Orange"),
        Range::fixed("339", "Orange"),
        Range::fixed("32", "Yas"),
        Range::fixed("30", "Expresso"),
        Range::fixed("36", "Hayo"),
    ],
};

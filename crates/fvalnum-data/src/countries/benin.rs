// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Benin (`BJ`, +229).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Benin.
pub const BJ: Country = Country {
    info: CountryInfo {
        iso2: "BJ",
        dial_code: "229",
        name: "Benin",
    },
    national_length: 10,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[2, 2, 2, 2, 2],
        international_groups: &[2, 2, 2, 2, 2],
    },
    ranges: &[
        // Mobile
        Range::mobile("0142", "MTN"),
        Range::mobile("0146", "MTN"),
        Range::mobile("015", "MTN"),
        Range::mobile("0161", "MTN"),
        Range::mobile("0162", "MTN"),
        Range::mobile("0166", "MTN"),
        Range::mobile("0167", "MTN"),
        Range::mobile("0169", "MTN"),
        Range::mobile("0190", "MTN"),
        Range::mobile("0191", "MTN"),
        Range::mobile("0196", "MTN"),
        Range::mobile("0197", "MTN"),
        Range::mobile("0145", "Moov"),
        Range::mobile("0155", "Moov"),
        Range::mobile("0158", "Moov"),
        Range::mobile("0160", "Moov"),
        Range::mobile("0163", "Moov"),
        Range::mobile("0164", "Moov"),
        Range::mobile("0165", "Moov"),
        Range::mobile("0168", "Moov"),
        Range::mobile("0194", "Moov"),
        Range::mobile("0195", "Moov"),
        Range::mobile("0198", "Moov"),
        Range::mobile("0199", "Moov"),
        Range::mobile("0128", "Celtiis"),
        Range::mobile("014", "Celtiis"),
        Range::mobile("0192", "Celtiis"),
        Range::mobile("0193", "Celtiis"),
        // Fixed
        Range::fixed("0120", "Celtiis"),
        Range::fixed("0121", "Celtiis"),
        Range::fixed("0122", "Celtiis"),
        Range::fixed("0123", "Celtiis"),
        Range::fixed("0124", "Celtiis"),
    ],
};

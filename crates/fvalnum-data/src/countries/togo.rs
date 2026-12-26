// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Togo (`TG`, +228).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Togo.
pub const TG: Country = Country {
    info: CountryInfo {
        iso2: "TG",
        dial_code: "228",
        name: "Togo",
    },
    national_length: 8,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[2, 2, 2, 2],
        international_groups: &[2, 2, 2, 2],
    },
    ranges: &[
        // Mobile
        Range::mobile("70", "Yas"),
        Range::mobile("71", "Yas"),
        Range::mobile("72", "Yas"),
        Range::mobile("73", "Yas"),
        Range::mobile("90", "Yas"),
        Range::mobile("91", "Yas"),
        Range::mobile("92", "Yas"),
        Range::mobile("93", "Yas"),
        Range::mobile("78", "Moov Africa"),
        Range::mobile("79", "Moov Africa"),
        Range::mobile("96", "Moov Africa"),
        Range::mobile("97", "Moov Africa"),
        Range::mobile("98", "Moov Africa"),
        Range::mobile("99", "Moov Africa"),
        // Fixed
        Range::fixed("222", "Yas"),
        Range::fixed("223", "Yas"),
        Range::fixed("224", "Yas"),
        Range::fixed("225", "Yas"),
        Range::fixed("226", "Yas"),
        Range::fixed("227", "Yas"),
        Range::fixed("232", "Yas"),
        Range::fixed("233", "Yas"),
        Range::fixed("244", "Yas"),
        Range::fixed("245", "Yas"),
        Range::fixed("255", "Yas"),
        Range::fixed("266", "Yas"),
        Range::fixed("267", "Yas"),
        Range::fixed("277", "Yas"),
    ],
};

// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Angola (`AO`, +244).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Angola.
pub const AO: Country = Country {
    info: CountryInfo {
        iso2: "AO",
        dial_code: "244",
        name: "Angola",
    },
    national_length: 9,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[3, 3, 3],
        international_groups: &[3, 3, 3],
    },
    ranges: &[
        // Mobile
        Range::mobile("92", "Unitel"),
        Range::mobile("93", "Unitel"),
        Range::mobile("94", "Unitel"),
        Range::mobile("97", "Unitel"),
        Range::mobile("91", "Movicel"),
        Range::mobile("99", "Movicel"),
        Range::mobile("95", "Africell"),
        Range::mobile("96", "Africell"),
    ],
};

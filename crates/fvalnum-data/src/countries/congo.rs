// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Republic of the Congo (`CG`, +242).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Republic of the Congo.
pub const CG: Country = Country {
    info: CountryInfo {
        iso2: "CG",
        dial_code: "242",
        name: "Republic of the Congo",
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
        Range::mobile("06", "MTN"),
        Range::mobile("05", "Airtel"),
        Range::mobile("04", "Airtel"),
        Range::mobile("01", "Equateur Telecom"),
        Range::mobile("0240", "Congo Telecom"),
        Range::mobile("0255", "Congo Telecom"),
        Range::mobile("0256", "Congo Telecom"),
        Range::mobile("0257", "Congo Telecom"),
        Range::mobile("0258", "Congo Telecom"),
        Range::mobile("0260", "Congo Telecom"),
        Range::mobile("0267", "Congo Telecom"),
        Range::mobile("0268", "Congo Telecom"),
        Range::mobile("0269", "Congo Telecom"),
        Range::mobile("02610", "Congo Telecom"),
        Range::mobile("02611", "Congo Telecom"),
        Range::mobile("02612", "Congo Telecom"),
        Range::mobile("02613", "Congo Telecom"),
        Range::mobile("02614", "Congo Telecom"),
        Range::mobile("02615", "Congo Telecom"),
        Range::mobile("02666", "Congo Telecom"),
        Range::mobile("02667", "Congo Telecom"),
        Range::mobile("02668", "Congo Telecom"),
        Range::mobile("02669", "Congo Telecom"),
        // Fixed
        Range::fixed("2221", "Congo Telecom"),
        Range::fixed("2222", "Congo Telecom"),
        Range::fixed("2223", "Congo Telecom"),
        Range::fixed("2224", "Congo Telecom"),
        Range::fixed("2225", "Congo Telecom"),
        Range::fixed("2228", "Congo Telecom"),
        Range::fixed("2229", "Congo Telecom"),
    ],
};

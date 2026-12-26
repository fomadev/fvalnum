// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Cameroon (`CM`, +237).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Cameroon.
pub const CM: Country = Country {
    info: CountryInfo {
        iso2: "CM",
        dial_code: "237",
        name: "Cameroon",
    },
    national_length: 9,
    trunk_prefix: None,
    format: Format {
        national_prefix: "",
        national_groups: &[1, 2, 2, 2, 2],
        international_groups: &[1, 2, 2, 2, 2],
    },
    ranges: &[
        // Mobile
        Range::mobile("650", "MTN"),
        Range::mobile("651", "MTN"),
        Range::mobile("652", "MTN"),
        Range::mobile("653", "MTN"),
        Range::mobile("654", "MTN"),
        Range::mobile("67", "MTN"),
        Range::mobile("680", "MTN"),
        Range::mobile("681", "MTN"),
        Range::mobile("682", "MTN"),
        Range::mobile("683", "MTN"),
        Range::mobile("640", "Orange"),
        Range::mobile("641", "Orange"),
        Range::mobile("642", "Orange"),
        Range::mobile("655", "Orange"),
        Range::mobile("656", "Orange"),
        Range::mobile("657", "Orange"),
        Range::mobile("658", "Orange"),
        Range::mobile("659", "Orange"),
        Range::mobile("686", "Orange"),
        Range::mobile("687", "Orange"),
        Range::mobile("688", "Orange"),
        Range::mobile("689", "Orange"),
        Range::mobile("69", "Orange"),
        Range::mobile("66", "Nexttel"),
        Range::mobile("684", "Nexttel"),
        Range::mobile("685", "Nexttel"),
        Range::mobile("62", "Camtel"),
        Range::mobile("242", "Camtel"),
        Range::mobile("243", "Camtel"),
        // Fixed
        Range::fixed("222", "Camtel"),
        Range::fixed("233", "Camtel"),
    ],
};

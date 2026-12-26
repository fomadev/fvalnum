// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Burundi (`BI`, +257).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Burundi.
pub const BI: Country = Country {
    info: CountryInfo {
        iso2: "BI",
        dial_code: "257",
        name: "Burundi",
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
        Range::mobile("29", "Leo"),
        Range::mobile("71", "Leo"),
        Range::mobile("72", "Leo"),
        Range::mobile("76", "Leo"),
        Range::mobile("79", "Leo"),
        Range::mobile("61", "Lumitel"),
        Range::mobile("62", "Lumitel"),
        Range::mobile("63", "Lumitel"),
        Range::mobile("64", "Lumitel"),
        Range::mobile("65", "Lumitel"),
        Range::mobile("66", "Lumitel"),
        Range::mobile("67", "Lumitel"),
        Range::mobile("68", "Lumitel"),
        Range::mobile("69", "Lumitel"),
        Range::mobile("77", "Onatel"),
        // Fixed
        Range::fixed("22", "Onatel"),
    ],
};

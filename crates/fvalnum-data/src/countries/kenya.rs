// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Kenya (`KE`, +254).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Kenya.
pub const KE: Country = Country {
    info: CountryInfo {
        iso2: "KE",
        dial_code: "254",
        name: "Kenya",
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
        Range::mobile("70", "Safaricom"),
        Range::mobile("71", "Safaricom"),
        Range::mobile("72", "Safaricom"),
        Range::mobile("74", "Safaricom"),
        Range::mobile("757", "Safaricom"),
        Range::mobile("758", "Safaricom"),
        Range::mobile("759", "Safaricom"),
        Range::mobile("768", "Safaricom"),
        Range::mobile("769", "Safaricom"),
        Range::mobile("79", "Safaricom"),
        Range::mobile("11", "Safaricom"),
        Range::mobile("140", "Safaricom"),
        Range::mobile("141", "Safaricom"),
        Range::mobile("142", "Safaricom"),
        Range::mobile("143", "Safaricom"),
        Range::mobile("144", "Safaricom"),
        Range::mobile("145", "Safaricom"),
        Range::mobile("146", "Safaricom"),
        Range::mobile("18", "Safaricom"),
        Range::mobile("73", "Airtel"),
        Range::mobile("75", "Airtel"),
        Range::mobile("76", "Airtel"),
        Range::mobile("78", "Airtel"),
        Range::mobile("100", "Airtel"),
        Range::mobile("101", "Airtel"),
        Range::mobile("102", "Airtel"),
        Range::mobile("103", "Airtel"),
        Range::mobile("104", "Airtel"),
        Range::mobile("105", "Airtel"),
        Range::mobile("106", "Airtel"),
        Range::mobile("107", "Airtel"),
        Range::mobile("108", "Airtel"),
        Range::mobile("135", "Airtel"),
        Range::mobile("136", "Airtel"),
        Range::mobile("137", "Airtel"),
        Range::mobile("138", "Airtel"),
        Range::mobile("139", "Airtel"),
        Range::mobile("77", "Telkom"),
        Range::mobile("761", "Telkom"),
        Range::mobile("120", "Telkom"),
        Range::mobile("124", "Finserve"),
        Range::mobile("747", "JTL"),
        Range::mobile("744", "Homeland Media"),
        Range::mobile("121", "Infura"),
        Range::mobile("130", "NRG Media"),
    ],
};

// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Nigeria (`NG`, +234).

use crate::{Country, CountryInfo, Format, Range};

/// Numbering plan of Nigeria.
pub const NG: Country = Country {
    info: CountryInfo {
        iso2: "NG",
        dial_code: "234",
        name: "Nigeria",
    },
    national_length: 10,
    trunk_prefix: Some("0"),
    format: Format {
        national_prefix: "0",
        national_groups: &[3, 3, 4],
        international_groups: &[3, 3, 4],
    },
    ranges: &[
        // Mobile
        Range::mobile("703", "MTN"),
        Range::mobile("704", "MTN"),
        Range::mobile("706", "MTN"),
        Range::mobile("707", "MTN"),
        Range::mobile("7025", "MTN"),
        Range::mobile("7026", "MTN"),
        Range::mobile("803", "MTN"),
        Range::mobile("806", "MTN"),
        Range::mobile("810", "MTN"),
        Range::mobile("813", "MTN"),
        Range::mobile("814", "MTN"),
        Range::mobile("816", "MTN"),
        Range::mobile("903", "MTN"),
        Range::mobile("906", "MTN"),
        Range::mobile("910", "MTN"),
        Range::mobile("913", "MTN"),
        Range::mobile("916", "MTN"),
        Range::mobile("701", "Airtel"),
        Range::mobile("708", "Airtel"),
        Range::mobile("802", "Airtel"),
        Range::mobile("808", "Airtel"),
        Range::mobile("812", "Airtel"),
        Range::mobile("901", "Airtel"),
        Range::mobile("902", "Airtel"),
        Range::mobile("904", "Airtel"),
        Range::mobile("907", "Airtel"),
        Range::mobile("911", "Airtel"),
        Range::mobile("912", "Airtel"),
        Range::mobile("705", "Glo"),
        Range::mobile("805", "Glo"),
        Range::mobile("807", "Glo"),
        Range::mobile("811", "Glo"),
        Range::mobile("815", "Glo"),
        Range::mobile("905", "Glo"),
        Range::mobile("915", "Glo"),
        Range::mobile("809", "9mobile"),
        Range::mobile("817", "9mobile"),
        Range::mobile("818", "9mobile"),
        Range::mobile("908", "9mobile"),
        Range::mobile("909", "9mobile"),
        Range::mobile("7021", "Ntel"),
        Range::mobile("7022", "Ntel"),
        Range::mobile("804", "Ntel"),
        Range::mobile("7020", "Smile"),
        Range::mobile("7024", "Prestel"),
        Range::mobile("7027", "Multilinks"),
        Range::mobile("709", "Multilinks"),
        Range::mobile("7028", "Starcomms"),
        Range::mobile("7029", "Starcomms"),
        Range::mobile("8190", "Starcomms"),
        Range::mobile("8191", "Starcomms"),
        Range::mobile("72", "Lebara"),
        Range::mobile("801", "MAFAB"),
    ],
};

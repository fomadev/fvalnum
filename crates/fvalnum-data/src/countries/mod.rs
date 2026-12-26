// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! The 26 supported countries, in the order of ValiNum 2.3.0.

mod angola;
mod benin;
mod botswana;
mod burkina_faso;
mod burundi;
mod cameroon;
mod central_african_republic;
mod congo;
mod drc;
mod equatorial_guinea;
mod gabon;
mod ghana;
mod ivory_coast;
mod kenya;
mod malawi;
mod mozambique;
mod namibia;
mod nigeria;
mod rwanda;
mod senegal;
mod south_sudan;
mod tanzania;
mod togo;
mod uganda;
mod zambia;
mod zimbabwe;

use crate::Country;

pub use angola::AO;
pub use benin::BJ;
pub use botswana::BW;
pub use burkina_faso::BF;
pub use burundi::BI;
pub use cameroon::CM;
pub use central_african_republic::CF;
pub use congo::CG;
pub use drc::CD;
pub use equatorial_guinea::GQ;
pub use gabon::GA;
pub use ghana::GH;
pub use ivory_coast::CI;
pub use kenya::KE;
pub use malawi::MW;
pub use mozambique::MZ;
pub use namibia::NA;
pub use nigeria::NG;
pub use rwanda::RW;
pub use senegal::SN;
pub use south_sudan::SS;
pub use tanzania::TZ;
pub use togo::TG;
pub use uganda::UG;
pub use zambia::ZM;
pub use zimbabwe::ZW;

/// Every supported country, in the order of ValiNum 2.3.0
/// (the order of `getSupportedCountries()`).
pub const COUNTRIES: &[&Country] = &[
    // Since 2.1.0
    &CD, &CG, &CM, &CI, &SN, // Since 2.2.0
    &AO, &GA, &CF, &GQ, &NG, &BJ, &TG, &GH, &ZM, &BF, // Since 2.3.0
    &BW, &ZW, &MZ, &SS, &KE, &UG, &RW, &BI, &TZ, &MW, &NA,
];

/// Detection tiers: national numbers are matched against the
/// countries of one tier at a time, oldest tier first, so that a
/// country added later never takes over a number an earlier
/// release already recognized.
pub const DETECTION_TIERS: &[&[&str]] = &[
    &["CD", "CG", "CM", "CI", "SN"],
    &["AO", "GA", "CF", "GQ", "NG", "BJ", "TG", "GH", "ZM", "BF"],
    &[
        "BW", "ZW", "MZ", "SS", "KE", "UG", "RW", "BI", "TZ", "MW", "NA",
    ],
];

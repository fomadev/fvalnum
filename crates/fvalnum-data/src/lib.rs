// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Numbering plans of the 26 countries supported by FvalNum.
//!
//! This crate only holds data: the dial code, national length,
//! trunk prefix, display format and operator ranges of every
//! country. The validation itself lives in `fvalnum-core`.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod countries;

pub use countries::*;

/// Kind of line a range belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineType {
    /// A mobile number.
    Mobile,
    /// A fixed (landline) number.
    Fixed,
}

impl LineType {
    /// The name used in the JSON contract: `"mobile"` or `"fixed"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            LineType::Mobile => "mobile",
            LineType::Fixed => "fixed",
        }
    }
}

/// Public identity of a country.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CountryInfo {
    /// ISO 3166-1 alpha-2 code, such as `"CD"`.
    pub iso2: &'static str,
    /// International dial code without `+`, such as `"243"`.
    pub dial_code: &'static str,
    /// English name of the country.
    pub name: &'static str,
}

/// How a national number is displayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Format {
    /// Written before the national groups (the trunk prefix, if any).
    pub national_prefix: &'static str,
    /// Digit groups of the national display.
    pub national_groups: &'static [usize],
    /// Digit groups of the international display.
    pub international_groups: &'static [usize],
}

/// A block of numbers assigned to one operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Range {
    /// First digits of the national number.
    pub prefix: &'static str,
    /// Operator the block belongs to.
    pub operator: &'static str,
    /// Mobile or fixed.
    pub line_type: LineType,
    /// When set, the complete national number must also match one
    /// of these templates (see [`matches_plan`]).
    pub plan: Option<&'static [&'static str]>,
}

impl Range {
    /// A mobile block identified by its prefix alone.
    pub const fn mobile(prefix: &'static str, operator: &'static str) -> Self {
        Self {
            prefix,
            operator,
            line_type: LineType::Mobile,
            plan: None,
        }
    }

    /// A fixed block identified by its prefix alone.
    pub const fn fixed(prefix: &'static str, operator: &'static str) -> Self {
        Self {
            prefix,
            operator,
            line_type: LineType::Fixed,
            plan: None,
        }
    }

    /// A mobile block whose numbers must also match `plan`.
    pub const fn mobile_matching(
        prefix: &'static str,
        operator: &'static str,
        plan: &'static [&'static str],
    ) -> Self {
        Self {
            prefix,
            operator,
            line_type: LineType::Mobile,
            plan: Some(plan),
        }
    }

    /// A fixed block whose numbers must also match `plan`.
    pub const fn fixed_matching(
        prefix: &'static str,
        operator: &'static str,
        plan: &'static [&'static str],
    ) -> Self {
        Self {
            prefix,
            operator,
            line_type: LineType::Fixed,
            plan: Some(plan),
        }
    }

    /// Whether `national` (digits only, trunk prefix removed)
    /// belongs to this block.
    pub fn contains(&self, national: &str) -> bool {
        national.starts_with(self.prefix)
            && self.plan.is_none_or(|plan| matches_plan(plan, national))
    }
}

/// Numbering plan of one country.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Country {
    /// Public identity.
    pub info: CountryInfo,
    /// Number of digits of a national number, trunk prefix excluded.
    pub national_length: usize,
    /// Digit dialed before a national number inside the country.
    pub trunk_prefix: Option<&'static str>,
    /// Display format.
    pub format: Format,
    /// Operator blocks.
    pub ranges: &'static [Range],
}

/// Whether `number` matches one of the templates of `plan`.
///
/// In a template, a digit stands for itself, `X` for any digit
/// and `[...]` for a digit class such as `[0-24-9]`. A template
/// matches a number of exactly the same number of positions.
pub fn matches_plan(plan: &[&str], number: &str) -> bool {
    plan.iter()
        .any(|template| matches_template(template.as_bytes(), number.as_bytes()))
}

fn matches_template(template: &[u8], number: &[u8]) -> bool {
    let mut t = 0;
    let mut n = 0;
    while t < template.len() {
        let Some(&digit) = number.get(n) else {
            return false;
        };
        if !digit.is_ascii_digit() {
            return false;
        }
        match template[t] {
            b'X' => t += 1,
            b'[' => {
                let mut found = false;
                t += 1;
                while template[t] != b']' {
                    let low = template[t];
                    let high = if template.get(t + 1) == Some(&b'-') {
                        t += 2;
                        template[t]
                    } else {
                        low
                    };
                    found |= (low..=high).contains(&digit);
                    t += 1;
                }
                if !found {
                    return false;
                }
                t += 1;
            }
            expected => {
                if expected != digit {
                    return false;
                }
                t += 1;
            }
        }
        n += 1;
    }
    n == number.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates() {
        assert!(matches_plan(&["33[0-24-9]X[46]XXXX"], "332046123"));
        assert!(!matches_plan(&["33[0-24-9]X[46]XXXX"], "333046123"));
        assert!(!matches_plan(&["33[0-24-9]X[46]XXXX"], "33204612"));
        assert!(!matches_plan(&["33[0-24-9]X[46]XXXX"], "3320461234"));
        assert!(matches_plan(&["2049XXXX", "25[34]XXXXX"], "25412345"));
        assert!(!matches_plan(&["2049XXXX"], "2049123a"));
    }

    #[test]
    fn tables() {
        assert_eq!(COUNTRIES.len(), 26);
        let tiered: usize = DETECTION_TIERS.iter().map(|t| t.len()).sum();
        assert_eq!(tiered, 26);
        for country in COUNTRIES {
            assert!(DETECTION_TIERS
                .iter()
                .any(|t| t.contains(&country.info.iso2)));
            for range in country.ranges {
                assert!(range.prefix.len() <= country.national_length);
            }
        }
    }
}

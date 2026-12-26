// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Replays `fixtures/parity.json`, produced by the reference
//! implementation (ValiNum 2.3.0), through the JSON contract.

use fvalnum_core::json::{fault_to_json, outcome_to_json, parse_options, Fault};
use fvalnum_core::{validate, validate_country};

/// Splits the fixture file into one JSON text per case: the file
/// is an array with one case per line.
fn cases() -> Vec<String> {
    let text = include_str!("../../../fixtures/parity.json");
    text.lines()
        .map(str::trim)
        .filter(|line| line.starts_with('{'))
        .map(|line| line.trim_end_matches(',').to_owned())
        .collect()
}

/// Extracts the JSON text of a member (`"key":<value>`) of a flat
/// case line, where the value is an object, array or string.
fn member<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let marker = format!("\"{key}\":");
    let start = line.find(&marker)? + marker.len();
    let bytes = line.as_bytes();
    let (mut depth, mut in_string, mut escaped) = (0i32, false, false);
    for (i, &b) in bytes.iter().enumerate().skip(start) {
        if in_string {
            match b {
                _ if escaped => escaped = false,
                b'\\' => escaped = true,
                b'"' => {
                    in_string = false;
                    if depth == 0 {
                        return Some(&line[start..=i]);
                    }
                }
                _ => {}
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&line[start..=i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Decodes a JSON string literal (the fixtures use the escapes
/// JSON.stringify writes).
fn decode(literal: &str) -> String {
    let options = parse_options(&format!("{{\"country\":{literal}}}")).expect("string literal");
    options.country.expect("string")
}

#[test]
fn parity_with_valinum_2_3_0() {
    let cases = cases();
    assert!(cases.len() > 10_000, "only {} cases", cases.len());

    let mut failures = Vec::new();
    for line in &cases {
        let input = decode(member(line, "input").expect("input"));
        let options = parse_options(member(line, "options").unwrap_or("{}")).expect("options");
        let expected = member(line, "expected")
            .or_else(|| member(line, "expectedFault").map(|_| ""))
            .expect("expectation");

        let actual = match member(line, "validateCountry") {
            Some(iso2) => outcome_to_json(validate_country(&input, &decode(iso2), &options)),
            None => outcome_to_json(validate(&input, &options)),
        };

        let wanted = if expected.is_empty() {
            let fault = member(line, "expectedFault").unwrap();
            format!("{{\"fault\":{fault}}}")
        } else {
            expected.to_owned()
        };
        if actual != wanted {
            failures.push(format!("{line}\n  got: {actual}"));
        }
    }

    // Keep the contract helpers linked in the test.
    let _ = fault_to_json(&Fault::from(
        validate("", &parse_options("{\"country\":\"XX\"}").unwrap()).unwrap_err(),
    ));

    assert!(
        failures.is_empty(),
        "{} of {} cases differ, first ones:\n{}",
        failures.len(),
        cases.len(),
        failures
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

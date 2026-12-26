// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! The JSON contract shared by every FvalNum binding.
//!
//! A validation result is written as:
//!
//! ```json
//! {"valid":true,
//!  "country":{"iso2":"CD","dialCode":"243","name":"Democratic Republic of the Congo"},
//!  "operator":{"name":"Vodacom","prefix":"82"},
//!  "number":{"national":"082 470 8027","international":"+243 824 708 027","e164":"+243824708027"},
//!  "lineType":"mobile",
//!  "error":null}
//! ```
//!
//! A call that cannot produce a result (an unsupported country,
//! options that are not valid JSON) is written as a fault:
//!
//! ```json
//! {"fault":{"kind":"UNSUPPORTED_COUNTRY","message":"Unsupported country: XX"}}
//! ```
//!
//! Options are read from a JSON object with the keys
//! `accept00Prefix`, `strict` (booleans), `country`,
//! `defaultCountry` (strings) and `countries` (array of strings).
//! A `null` value counts as absent; unknown keys are ignored.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write};

use crate::{CountryInfo, Options, UnsupportedCountry, ValidationResult};

/// Kind of a fault: why a call produced no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FaultKind {
    /// A country code of the options or of the call is not supported.
    UnsupportedCountry,
    /// The options are not a valid JSON object of the contract.
    InvalidOptions,
    /// The input is not valid UTF-8 (or is missing).
    InvalidInput,
}

impl FaultKind {
    /// The kind used in the JSON contract.
    pub const fn as_str(self) -> &'static str {
        match self {
            FaultKind::UnsupportedCountry => "UNSUPPORTED_COUNTRY",
            FaultKind::InvalidOptions => "INVALID_OPTIONS",
            FaultKind::InvalidInput => "INVALID_INPUT",
        }
    }
}

/// A call that produced no result.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Fault {
    /// What went wrong.
    pub kind: FaultKind,
    /// A message for humans.
    pub message: String,
}

impl Fault {
    /// A fault of the given kind.
    pub fn new(kind: FaultKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl From<UnsupportedCountry> for Fault {
    fn from(error: UnsupportedCountry) -> Self {
        let mut message = String::new();
        let _ = write!(message, "{error}");
        Self::new(FaultKind::UnsupportedCountry, message)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.as_str(), self.message)
    }
}

impl core::error::Error for Fault {}

/* ------------------------------------------------------------------ */
/* Writing                                                            */
/* ------------------------------------------------------------------ */

fn string(out: &mut String, value: &str) {
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn country(out: &mut String, info: &CountryInfo) {
    out.push_str("{\"iso2\":");
    string(out, info.iso2);
    out.push_str(",\"dialCode\":");
    string(out, info.dial_code);
    out.push_str(",\"name\":");
    string(out, info.name);
    out.push('}');
}

/// Writes a validation result.
pub fn result_to_json(result: &ValidationResult) -> String {
    let mut out = String::with_capacity(320);
    out.push_str("{\"valid\":");
    out.push_str(if result.valid { "true" } else { "false" });

    out.push_str(",\"country\":");
    match &result.country {
        Some(info) => country(&mut out, info),
        None => out.push_str("null"),
    }

    out.push_str(",\"operator\":");
    match &result.operator {
        Some(operator) => {
            out.push_str("{\"name\":");
            string(&mut out, operator.name);
            out.push_str(",\"prefix\":");
            string(&mut out, operator.prefix);
            out.push('}');
        }
        None => out.push_str("null"),
    }

    out.push_str(",\"number\":");
    match &result.number {
        Some(number) => {
            out.push_str("{\"national\":");
            string(&mut out, &number.national);
            out.push_str(",\"international\":");
            string(&mut out, &number.international);
            out.push_str(",\"e164\":");
            string(&mut out, &number.e164);
            out.push('}');
        }
        None => out.push_str("null"),
    }

    out.push_str(",\"lineType\":");
    match result.line_type {
        Some(line_type) => string(&mut out, line_type.as_str()),
        None => out.push_str("null"),
    }

    out.push_str(",\"error\":");
    match result.error {
        Some(error) => string(&mut out, error.as_str()),
        None => out.push_str("null"),
    }

    out.push('}');
    out
}

/// Writes a fault.
pub fn fault_to_json(fault: &Fault) -> String {
    let mut out = String::from("{\"fault\":{\"kind\":");
    string(&mut out, fault.kind.as_str());
    out.push_str(",\"message\":");
    string(&mut out, &fault.message);
    out.push_str("}}");
    out
}

/// Writes a result, or the fault that prevented it.
pub fn outcome_to_json<E: Into<Fault>>(outcome: Result<ValidationResult, E>) -> String {
    match outcome {
        Ok(result) => result_to_json(&result),
        Err(error) => fault_to_json(&error.into()),
    }
}

/// Writes the list of supported countries.
pub fn countries_to_json() -> String {
    let mut out = String::from("[");
    for (i, info) in crate::supported_countries().enumerate() {
        if i > 0 {
            out.push(',');
        }
        country(&mut out, info);
    }
    out.push(']');
    out
}

/* ------------------------------------------------------------------ */
/* Reading                                                            */
/* ------------------------------------------------------------------ */

enum Value {
    Null,
    Bool(bool),
    Number,
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

struct Parser<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: usize,
}

const MAX_DEPTH: usize = 64;

fn invalid(message: &str) -> Fault {
    Fault::new(FaultKind::InvalidOptions, message)
}

impl Parser<'_> {
    fn space(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.bytes.get(self.at) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> bool {
        self.space();
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn literal(&mut self, word: &str, value: Value) -> Result<Value, Fault> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(value)
        } else {
            Err(invalid("Options are not valid JSON"))
        }
    }

    fn value(&mut self) -> Result<Value, Fault> {
        self.space();
        match self.bytes.get(self.at) {
            Some(b'n') => self.literal("null", Value::Null),
            Some(b't') => self.literal("true", Value::Bool(true)),
            Some(b'f') => self.literal("false", Value::Bool(false)),
            Some(b'"') => self.string().map(Value::String),
            Some(b'[') => self.nested(|p| p.array()),
            Some(b'{') => self.nested(|p| p.object()),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(invalid("Options are not valid JSON")),
        }
    }

    fn nested(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<Value, Fault>,
    ) -> Result<Value, Fault> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(invalid("Options are nested too deeply"));
        }
        let value = read(self);
        self.depth -= 1;
        value
    }

    fn number(&mut self) -> Result<Value, Fault> {
        let start = self.at;
        if self.bytes[self.at] == b'-' {
            self.at += 1;
        }
        let digits = |p: &mut Self| {
            let from = p.at;
            while p.bytes.get(p.at).is_some_and(u8::is_ascii_digit) {
                p.at += 1;
            }
            p.at > from
        };
        let leading_zero = self.bytes.get(self.at) == Some(&b'0');
        let int_start = self.at;
        if !digits(self) || (leading_zero && self.at - int_start > 1) {
            return Err(invalid("Options are not valid JSON"));
        }
        if self.bytes.get(self.at) == Some(&b'.') {
            self.at += 1;
            if !digits(self) {
                return Err(invalid("Options are not valid JSON"));
            }
        }
        if let Some(b'e' | b'E') = self.bytes.get(self.at) {
            self.at += 1;
            if let Some(b'+' | b'-') = self.bytes.get(self.at) {
                self.at += 1;
            }
            if !digits(self) {
                return Err(invalid("Options are not valid JSON"));
            }
        }
        debug_assert!(self.at > start);
        Ok(Value::Number)
    }

    fn hex4(&mut self) -> Result<u32, Fault> {
        let hex = self
            .bytes
            .get(self.at..self.at + 4)
            .and_then(|h| core::str::from_utf8(h).ok())
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .ok_or_else(|| invalid("Options are not valid JSON"))?;
        self.at += 4;
        Ok(hex)
    }

    fn string(&mut self) -> Result<String, Fault> {
        self.at += 1; // opening quote
        let mut out = String::new();
        loop {
            let start = self.at;
            while let Some(&b) = self.bytes.get(self.at) {
                if b == b'"' || b == b'\\' || b < 0x20 {
                    break;
                }
                self.at += 1;
            }
            // The input is valid UTF-8 and the run stops on ASCII bytes.
            out.push_str(
                core::str::from_utf8(&self.bytes[start..self.at])
                    .map_err(|_| invalid("Options are not valid UTF-8"))?,
            );
            match self.bytes.get(self.at) {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let escape = *self
                        .bytes
                        .get(self.at)
                        .ok_or_else(|| invalid("Options are not valid JSON"))?;
                    self.at += 1;
                    match escape {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let high = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&high)
                                && self.bytes[self.at..].starts_with(b"\\u")
                            {
                                self.at += 2;
                                let low = self.hex4()?;
                                if (0xDC00..0xE000).contains(&low) {
                                    0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)
                                } else {
                                    // An unpaired surrogate, then another escape.
                                    out.push('\u{FFFD}');
                                    low
                                }
                            } else {
                                high
                            };
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err(invalid("Options are not valid JSON")),
                    }
                }
                _ => return Err(invalid("Options are not valid JSON")),
            }
        }
    }

    fn array(&mut self) -> Result<Value, Fault> {
        self.at += 1;
        let mut items = Vec::new();
        if self.eat(b']') {
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.value()?);
            if self.eat(b']') {
                return Ok(Value::Array(items));
            }
            if !self.eat(b',') {
                return Err(invalid("Options are not valid JSON"));
            }
        }
    }

    fn object(&mut self) -> Result<Value, Fault> {
        self.at += 1;
        let mut members = Vec::new();
        if self.eat(b'}') {
            return Ok(Value::Object(members));
        }
        loop {
            self.space();
            if self.bytes.get(self.at) != Some(&b'"') {
                return Err(invalid("Options are not valid JSON"));
            }
            let key = self.string()?;
            if !self.eat(b':') {
                return Err(invalid("Options are not valid JSON"));
            }
            members.push((key, self.value()?));
            if self.eat(b'}') {
                return Ok(Value::Object(members));
            }
            if !self.eat(b',') {
                return Err(invalid("Options are not valid JSON"));
            }
        }
    }
}

fn boolean(key: &str, value: Value) -> Result<Option<bool>, Fault> {
    match value {
        Value::Null => Ok(None),
        Value::Bool(b) => Ok(Some(b)),
        _ => Err(wrong_type(key, "a boolean")),
    }
}

fn text(key: &str, value: Value) -> Result<Option<String>, Fault> {
    match value {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s)),
        _ => Err(wrong_type(key, "a string")),
    }
}

fn wrong_type(key: &str, expected: &str) -> Fault {
    let mut message = String::new();
    let _ = write!(message, "Option \"{key}\" must be {expected}");
    invalid(&message)
}

/// Reads options from JSON. An empty or blank text gives the
/// default options.
pub fn parse_options(json: &str) -> Result<Options, Fault> {
    let mut options = Options::default();
    if json.trim().is_empty() {
        return Ok(options);
    }

    let mut parser = Parser {
        bytes: json.as_bytes(),
        at: 0,
        depth: 0,
    };
    let value = parser.value()?;
    parser.space();
    if parser.at != parser.bytes.len() {
        return Err(invalid("Options are not valid JSON"));
    }

    let members = match value {
        Value::Null => return Ok(options),
        Value::Object(members) => members,
        _ => return Err(invalid("Options must be a JSON object")),
    };

    for (key, value) in members {
        match key.as_str() {
            "accept00Prefix" => {
                options.accept_00_prefix = boolean(&key, value)?.unwrap_or(true);
            }
            "strict" => options.strict = boolean(&key, value)?.unwrap_or(false),
            "country" => options.country = text(&key, value)?,
            "defaultCountry" => options.default_country = text(&key, value)?,
            "countries" => {
                options.countries = match value {
                    Value::Null => None,
                    Value::Array(items) => Some(
                        items
                            .into_iter()
                            .map(|item| match item {
                                Value::String(s) => Ok(s),
                                _ => Err(wrong_type("countries", "an array of strings")),
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                    ),
                    _ => return Err(wrong_type(&key, "an array of strings")),
                };
            }
            _ => {}
        }
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn options() {
        let o = parse_options(
            r#" {"strict":true,"accept00Prefix":false,"country":"cd","defaultCountry":null,
                "countries":["SN","\u004BE"],"extra":{"a":[1,-2.5e3,"x\"y"]}} "#,
        )
        .unwrap();
        assert!(o.strict);
        assert!(!o.accept_00_prefix);
        assert_eq!(o.country.as_deref(), Some("cd"));
        assert_eq!(o.default_country, None);
        assert_eq!(
            o.countries,
            Some(vec![String::from("SN"), String::from("KE")])
        );
        assert_eq!(parse_options("").unwrap(), Options::default());
        assert_eq!(parse_options("null").unwrap(), Options::default());
    }

    #[test]
    fn bad_options() {
        for bad in [
            "{",
            "[]",
            "{\"strict\":1}",
            "{\"countries\":[1]}",
            "{} x",
            "{\"a\":01}",
            "\"x",
        ] {
            assert_eq!(
                parse_options(bad).unwrap_err().kind,
                FaultKind::InvalidOptions,
                "{bad}"
            );
        }
        let deep = "[".repeat(200);
        assert!(parse_options(&deep).is_err());
    }

    #[test]
    fn escaping() {
        let mut out = String::new();
        string(&mut out, "a\"b\\c\u{1}é");
        assert_eq!(out, "\"a\\\"b\\\\c\\u0001é\"");
    }
}

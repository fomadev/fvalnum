// Copyright (c) 2026 Fordima Inc. All rights reserved.
// Licensed under the Fordima Public License (FPL) v1.0.
// See the LICENSE file in the project root for full license information.

//! Input clean-up.

use alloc::string::String;

/// The input without separators.
pub(crate) struct Normalized {
    /// Digits (and anything else that is not a separator),
    /// with a leading `00` turned into `+`.
    pub value: String,
    /// Whether `value` starts with `+`.
    pub international: bool,
}

/// Whitespace, as JavaScript's `trim()` and `\s` define it
/// (ECMAScript WhiteSpace and LineTerminator).
///
/// It differs from [`char::is_whitespace`]: U+FEFF is whitespace
/// here, U+0085 is not.
pub(crate) fn is_space(c: char) -> bool {
    const SPACES: &[char] = &[
        '\t', '\n', '\u{0B}', '\u{0C}', '\r', ' ', '\u{A0}', '\u{1680}', '\u{2028}', '\u{2029}',
        '\u{202F}', '\u{205F}', '\u{3000}', '\u{FEFF}',
    ];
    SPACES.contains(&c) || ('\u{2000}'..='\u{200A}').contains(&c)
}

/// Removes spaces, dots, dashes and parentheses, and reads a
/// leading `00` as `+` when `accept_00_prefix` is set.
pub(crate) fn normalize(input: &str, accept_00_prefix: bool) -> Normalized {
    let mut value: String = input
        .chars()
        .filter(|&c| !(is_space(c) || matches!(c, '(' | ')' | '.' | '-')))
        .collect();

    if accept_00_prefix && value.starts_with("00") {
        value.replace_range(..2, "+");
    }

    let international = value.starts_with('+');
    Normalized {
        value,
        international,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separators() {
        let n = normalize(" (082) 470.80-27\u{3000}", true);
        assert_eq!(n.value, "0824708027");
        assert!(!n.international);
    }

    #[test]
    fn double_zero() {
        assert_eq!(normalize("00243 82", true).value, "+24382");
        assert!(normalize("00243 82", true).international);
        assert_eq!(normalize("00243 82", false).value, "0024382");
    }

    #[test]
    fn javascript_whitespace() {
        assert!(is_space('\u{FEFF}'));
        assert!(!is_space('\u{85}'));
        assert_eq!(normalize("\u{85}1", true).value, "\u{85}1");
    }
}

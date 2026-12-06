//! Why a regular expression could not become a `RegexLiteral`: the regex area's closed refusal set.
//!
//! The regular-expression literal node is M1A's (`domain::ts_module::regex_literal`); this enum is the
//! vocabulary its validator refuses with, chartered first so the printer and its tests share one
//! spelling. Each variant is a lexical rule of ECMA-262's RegularExpressionLiteral that a body or a
//! flag set can break. The HTML script-data hazards are NOT refusals here: per typewright-v1 plan D5
//! (CORRECTED 2026-10-15) the printer writes them escaped instead: `<\/script` for `</script`, and
//! `<[!]--` for `<!--` (plan §8.3 O-16, 2026-10-15: a character class, valid under every flag
//! including `u` and `v`; a backslash before the `!` is an invalid identity escape, a SyntaxError
//! under `u` and `v`).
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. Seven refusals; no `Other` (ch15 §172 appends).
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): the `<!--` spelling corrected to
//!   `<[!]--` per plan §8.3 O-16 (it had named the backslash-escaped `!`); docs only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Why a regular-expression body or flag set was refused.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum RegexError {
  /// An empty body prints as `//`, which is a line comment, not a regular expression.
  #[error("a regular expression body must not be empty: `//` would print a comment")]
  EmptyBody,
  /// A `/` outside a character class, not preceded by `\`, would end the literal early.
  #[error("unescaped `/` at byte {index} outside a character class would end the literal early")]
  UnescapedSlash {
    /// The byte offset of the slash in the body.
    index: usize,
  },
  /// A line terminator (LF, CR, U+2028, U+2029) cannot appear in a regular-expression literal.
  #[error("line terminator at byte {index}: a regular-expression literal is one line")]
  LineTerminator {
    /// The byte offset of the terminator in the body.
    index: usize,
  },
  /// A `[` opened a character class that the body never closes.
  #[error("a character class opened in the body is never closed with `]`")]
  UnterminatedClass,
  /// The body ends with a lone `\`, which would escape the closing `/`.
  #[error("the body ends with a lone `\\`, which would escape the closing `/`")]
  TrailingBackslash,
  /// A flag outside ECMA-262's flag set (`d`, `g`, `i`, `m`, `s`, `u`, `v`, `y`).
  #[error("unknown regular-expression flag {flag:?}")]
  UnknownFlag {
    /// The refused flag.
    flag: char,
  },
  /// A flag given twice, which is an early SyntaxError.
  #[error("regular-expression flag {flag:?} is given twice")]
  DuplicateFlag {
    /// The repeated flag.
    flag: char,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn messages_carry_the_position_or_the_flag() {
    // Test: the positional and flag variants print their datum.
    // Justification: the validator's caller must be able to find the offending byte or flag.
    let slash = super::RegexError::UnescapedSlash { index: 4 };
    std::assert!(slash.to_string().contains("byte 4"));
    let terminator = super::RegexError::LineTerminator { index: 2 };
    std::assert!(terminator.to_string().contains("byte 2"));
    let unknown = super::RegexError::UnknownFlag { flag: 'x' };
    std::assert!(unknown.to_string().contains("'x'"));
    let duplicate = super::RegexError::DuplicateFlag { flag: 'g' };
    std::assert!(duplicate.to_string().contains("'g'"));
    std::assert!(
      super::RegexError::TrailingBackslash
        .to_string()
        .contains("`\\`")
    );
  }
}

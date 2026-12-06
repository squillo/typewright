//! `CharClass`: a closed set of regular-expression character classes, each a compile-time constant.
//!
//! There is no constructor: a class is one of the associated consts, so a pattern never comes from a string the
//! program computes, and no general regular expression is offered (pinned by `tests/ui`). Only ASCII letters and
//! digits today (`ASCII_ALNUM`); each class matches single UTF-16 code units, so it is the same with and without
//! the `u` flag. The printed literals are `RegexLiteral`'s.
//!
//! Revision History
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A closed regular-expression character class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharClass {
  outside: &'static str,
}

impl CharClass {
  /// `[a-zA-Z0-9]`: the ASCII letters and digits.
  pub const ASCII_ALNUM: CharClass = CharClass {
    outside: "[^a-zA-Z0-9]",
  };

  /// Its complement as a regular-expression body: `[^…]`.
  pub fn outside(self) -> &'static str {
    self.outside
  }
}

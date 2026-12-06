//! `RegexLiteral`: a regular-expression literal, `/body/flags`, made only from a closed `CharClass`.
//!
//! No general regular expression is offered: the only body is a class's complement (`outside`), compile-time
//! constants that hold no `/`, line terminator, `<` or trailing `\`, and the only flag is `g`. So the literal
//! needs none of the validation `RegexError` names, and both projections print it as it is.
//!
//! Revision History
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the node, filled: a body from a `CharClass` and the global flag.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `/body/flags`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegexLiteral {
  body: &'static str,
  flags: &'static str,
}

impl RegexLiteral {
  /// `/[^…]/g`: every code unit outside `class`.
  pub fn every_outside(class: crate::domain::ts_module::char_class::CharClass) -> RegexLiteral {
    RegexLiteral {
      body: class.outside(),
      flags: "g",
    }
  }

  /// The body, between the slashes.
  pub fn body(&self) -> &'static str {
    self.body
  }

  /// The flags, after the closing slash.
  pub fn flags(&self) -> &'static str {
    self.flags
  }
}

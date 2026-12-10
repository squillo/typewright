//! `RegexLiteral`: a regular-expression literal, `/body/flags`, made only from a closed `CharClass` or as a run of
//! white space.
//!
//! No general regular expression is offered: the only bodies are a class's complement (`outside`) and `\s+`, one or
//! more code units of white space, compile-time constants that hold no `/`, line terminator, `<` or trailing `\`,
//! and the only flags are `g` and none. So the literal needs none of the validation `RegexError` names, and both
//! projections print it as it is.
//!
//! Revision History
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the node, filled: a body from a `CharClass` and the global flag.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `every_whitespace_run` (`/\s+/g`) and `whitespace_run` (`/\s+/`), with their body `WHITESPACE_RUN`, appended LAST; the module doc names the second body and the empty flags.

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

  /// `/\s+/g`: every run of white space, as `replace` reads a global pattern.
  pub fn every_whitespace_run() -> RegexLiteral {
    RegexLiteral {
      body: RegexLiteral::WHITESPACE_RUN,
      flags: "g",
    }
  }

  /// `/\s+/`: a run of white space with no flag, as `split` reads a separator (it finds every match without `g`).
  pub fn whitespace_run() -> RegexLiteral {
    RegexLiteral {
      body: RegexLiteral::WHITESPACE_RUN,
      flags: "",
    }
  }

  /// `\s+`: one or more code units of ECMAScript's WhiteSpace or LineTerminator, the set `String.prototype.trim`
  /// removes. It is the same with and without the `u` flag.
  const WHITESPACE_RUN: &'static str = r"\s+";
}

//! Why a name could not become a `JsIdent`: the identifier area's closed refusal set.
//!
//! A generated identifier is an ASCII identifier that is not a reserved word and not a restricted
//! global; every way a candidate can fail that is a variant here, and each `Display` message names
//! the candidate and the fix, because a refusal a caller cannot act on is a refusal that gets
//! unwrapped. No `Other` arm: a new refusal is a LAST-POSITION variant (the design book ch15 §172).
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. Empty, invalid start, invalid character, reserved.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): LAST-POSITION `RestrictedGlobal`
//!   (`undefined`, `NaN`, `Infinity`).
//! - 2026-10-24T19:45:00Z @AI(typewright-v1 P1): LAST-POSITION `HtmlSinkName` (a member named `innerHTML`,
//!   `outerHTML`, `insertAdjacentHTML`, `write` or `writeln`), refused by `MemberName`; `JsIdent` itself
//!   does not produce it.
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): `UnicodeStart`, `UnicodeCharacter`, `HiddenCharacter` and `NotNormalized`, appended last, for `UnicodeIdent`.
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): `KeyIsAName`, appended last, for `IndexKey::string`.
//! - 2026-11-18T19:20:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Reserve the name"): `GeneratorName` appended, last.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): `HtmlSinkName`'s doc names the one table, `HTML_SINK_NAMES`, now eleven names; the message is unchanged.
//! - 2026-11-29T17:32:37Z @AI(typewright-v1 FU, on the owner's ruling "Intersect with TS 6.0.3"): Name an identifier character the pinned scanner refuses.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Why a candidate name was refused as a [`crate::domain::js_literal::js_ident::JsIdent`].
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum IdentError {
  /// The candidate was the empty string. An empty name cannot bind anything.
  #[error("an identifier must not be empty: name the binding")]
  Empty,
  /// The first character cannot start a generated identifier.
  #[error(
    "identifier {ident:?} starts with {found:?}: a generated identifier starts with an ASCII \
     letter, `_` or `$`"
  )]
  InvalidStart {
    /// The candidate as given.
    ident: std::string::String,
    /// The offending first character.
    found: char,
  },
  /// A later character cannot continue a generated identifier.
  #[error(
    "identifier {ident:?} carries {found:?} at byte {index}: a generated identifier continues \
     with ASCII letters, ASCII digits, `_` or `$` only"
  )]
  InvalidCharacter {
    /// The candidate as given.
    ident: std::string::String,
    /// The offending character.
    found: char,
    /// The byte offset of `found` in `ident`.
    index: usize,
  },
  /// The candidate is a reserved word (strict-mode JavaScript, which modules always are).
  #[error("identifier {ident:?} is a reserved word in strict-mode JavaScript: choose another name")]
  ReservedWord {
    /// The candidate as given.
    ident: std::string::String,
  },
  /// The candidate names a non-configurable global property (`undefined`, `NaN`, `Infinity`),
  /// which a classic script cannot declare at top level.
  #[error(
    "identifier {ident:?} names a non-configurable global property: a top-level declaration of it \
     throws in a classic script; choose another name"
  )]
  RestrictedGlobal {
    /// The candidate as given.
    ident: std::string::String,
  },
  /// The candidate is a member name through which a script parses a string as HTML, one of
  /// `domain::ts_module::html_sink_names::HTML_SINK_NAMES` (`innerHTML`, `outerHTML`, `insertAdjacentHTML`,
  /// `setHTMLUnsafe`, `parseHTMLUnsafe`, `createContextualFragment`, `parseFromString`, `srcdoc`, `write`,
  /// `writeln`, `execCommand`). Markup reaches the sinks of `HtmlSinkApi` through the typed sink node, which
  /// takes a `TrustedHtml`, and the others not at all; an untyped member access of any of these names, read
  /// or written, is refused.
  #[error(
    "member name {ident:?} reaches an HTML sink: write markup through `HtmlSinkWrite` with a \
     `TrustedHtml`; an untyped access of it, read or written, is refused so no markup reaches a \
     sink unchecked"
  )]
  HtmlSinkName {
    /// The candidate as given.
    ident: std::string::String,
  },
  /// The first character cannot start a Unicode identifier. Returned only by `UnicodeIdent::new`. Appended
  /// last (TW-11 L14), as the three below.
  #[error(
    "identifier {ident:?} starts with {found:?}: a Unicode identifier starts with a letter (XID_Start), \
     `_` or `$`"
  )]
  UnicodeStart {
    /// The candidate as given.
    ident: std::string::String,
    /// The offending first character.
    found: char,
  },
  /// A later character cannot continue a Unicode identifier.
  #[error(
    "identifier {ident:?} carries {found:?} at byte {index}: a Unicode identifier continues with \
     letters, marks, digits and connectors (XID_Continue), `_` or `$` only"
  )]
  UnicodeCharacter {
    /// The candidate as given.
    ident: std::string::String,
    /// The offending character.
    found: char,
    /// The byte offset of `found` in `ident`.
    index: usize,
  },
  /// The candidate carries a character a reader cannot see or that reorders the text: a bidirectional
  /// control, a zero-width joiner or non-joiner, a variation selector or another default-ignorable code
  /// point. Two names that differ only by one would look the same.
  #[error(
    "identifier {ident:?} carries the invisible or reordering character U+{code:04X} at byte {index}: \
     remove it"
  )]
  HiddenCharacter {
    /// The candidate as given.
    ident: std::string::String,
    /// The code point of the offending character.
    code: u32,
    /// The byte offset of the character in `ident`.
    index: usize,
  },
  /// The candidate is not in Unicode Normalization Form C. It is refused, never rewritten: the same
  /// visible name spelled two ways must not be two names, and a printed name is always the caller's bytes.
  #[error(
    "identifier {ident:?} is not in Unicode Normalization Form C: pass the composed (NFC) spelling"
  )]
  NotNormalized {
    /// The candidate as given.
    ident: std::string::String,
  },
  /// An index key that a `.` could spell (`a['b']` is `a.b`). A property has one spelling, and an index must
  /// not reach a name a member access refuses (an HTML sink) or one with a meaning of its own (`__proto__`).
  /// Appended last (TW-11 L4).
  #[error(
    "index key {key:?} is a property name: spell it as a member access, which checks it, not as an index"
  )]
  KeyIsAName {
    /// The key as given.
    key: std::string::String,
  },
  /// The candidate is the name of the Trusted Types wrapper the printer writes
  /// (`domain::js_literal::trusted_html_wrapper`). Code that could call it could turn any string into trusted
  /// HTML, so no model code may spell it. Appended last (TW-11, Trusted Types).
  #[error(
    "identifier {ident:?} is reserved for the Trusted Types wrapper the printer writes: choose another name"
  )]
  GeneratorName {
    /// The candidate as given.
    ident: std::string::String,
  },
  /// The character passes XID but the pinned TypeScript scanner refuses it in this position.
  #[error(
    "TypeScript 6.0.3 cannot read {found:?} at byte {index} in identifier {ident:?}: choose another spelling"
  )]
  PinnedCompilerCharacter {
    /// The candidate as given.
    ident: std::string::String,
    /// The offending character.
    found: char,
    /// The byte offset of the character in `ident`.
    index: usize,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_message_names_the_candidate() {
    // Test: each variant's Display carries the refused text.
    // Justification: a refusal that does not say WHAT it refused cannot be acted on.
    let invalid_start = super::IdentError::InvalidStart {
      ident: std::string::String::from("1abc"),
      found: '1',
    };
    std::assert!(invalid_start.to_string().contains("\"1abc\""));
    let invalid_char = super::IdentError::InvalidCharacter {
      ident: std::string::String::from("a-b"),
      found: '-',
      index: 1,
    };
    std::assert!(invalid_char.to_string().contains("byte 1"));
    let reserved = super::IdentError::ReservedWord {
      ident: std::string::String::from("class"),
    };
    std::assert!(reserved.to_string().contains("\"class\""));
    std::assert!(super::IdentError::Empty.to_string().contains("empty"));
    let restricted = super::IdentError::RestrictedGlobal {
      ident: std::string::String::from("NaN"),
    };
    std::assert!(restricted.to_string().contains("\"NaN\""));
    let sink = super::IdentError::HtmlSinkName {
      ident: std::string::String::from("innerHTML"),
    };
    let message = sink.to_string();
    std::assert!(message.contains("\"innerHTML\""));
    std::assert!(message.contains("HtmlSinkWrite") && message.contains("TrustedHtml"));
  }
}

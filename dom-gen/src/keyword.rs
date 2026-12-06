//! `Keyword`: a TypeScript keyword type, of the ones the vendored files use (`symbol` and `object` are not).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A keyword type, as the file writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Keyword {
  /// `any`.
  Any,
  /// `unknown`.
  Unknown,
  /// `never`.
  Never,
  /// `void`.
  Void,
  /// `undefined`.
  Undefined,
  /// `null`.
  Null,
  /// `string`.
  String,
  /// `number`.
  Number,
  /// `boolean`.
  Boolean,
  /// `bigint`.
  BigInt,
}

impl Keyword {
  /// The keyword as TypeScript spells it.
  pub const fn text(self) -> &'static str {
    match self {
      Keyword::Any => "any",
      Keyword::Unknown => "unknown",
      Keyword::Never => "never",
      Keyword::Void => "void",
      Keyword::Undefined => "undefined",
      Keyword::Null => "null",
      Keyword::String => "string",
      Keyword::Number => "number",
      Keyword::Boolean => "boolean",
      Keyword::BigInt => "bigint",
    }
  }
}

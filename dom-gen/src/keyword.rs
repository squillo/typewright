//! `Keyword`: a TypeScript keyword type, of the ones the vendored files use (`symbol` and `object` are not).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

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

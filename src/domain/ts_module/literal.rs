//! `Literal`: the literal expression nodes (string, number, boolean, `null`).
//!
//! A string literal prints ONLY through the one encoder (`domain::js_literal::encode_into`, plan D5),
//! in the print style's quote; this module never escapes a character itself (SQUILLO_BOOK ch15 §187,
//! §527 "The one encoder"). Any Rust string is a valid value: the encoder makes every one a
//! single-line literal with no raw HTML script-data hazard and no raw U+2028/U+2029.
//!
//! A number is any `f64` and always prints (the printer is total): a finite value as Rust's shortest
//! round-trip decimal (never exponent notation), a negative value (and `-0`) with a leading `-`,
//! `NaN` and `Infinity` as reads of the two globals no generated binding can shadow (`JsIdent`
//! refuses both names). Every NaN prints `NaN`. Regular expressions are `regex_literal`'s (M1A).
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `Literal::{String, Number, Boolean, Null}`.

/// A literal value in an expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
  /// A string, printed through the one encoder in the print style's quote.
  String(std::string::String),
  /// A number.
  Number(f64),
  /// `true` or `false`.
  Boolean(bool),
  /// `null`.
  Null,
}

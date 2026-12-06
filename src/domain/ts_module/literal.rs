//! `Literal`: the literal expression nodes (string, number, boolean, `null`, `undefined`).
//!
//! A string literal prints ONLY through the one encoder (`domain::js_literal::encode_into`, plan D5),
//! in the print style's quote; this module never escapes a character itself (the design book ch15 §187,
//! §527 "The one encoder"). Any Rust string is a valid value: the encoder makes every one a
//! single-line literal with no raw HTML script-data hazard and no raw U+2028/U+2029.
//!
//! A number is any `f64` and always prints (the printer is total): a finite value as Rust's shortest
//! round-trip decimal (never exponent notation), a negative value (and `-0`) with a leading `-`,
//! `NaN` and `Infinity` as reads of the two globals no generated binding can shadow (`JsIdent`
//! refuses both names). Every NaN prints `NaN`. Regular expressions are `regex_literal`'s (M1A).
//!
//! `undefined` is a read of the global of that name, which, like `NaN`, no generated binding can shadow
//! (`JsIdent` refuses it). It is a literal here, not a name, because `Name` refuses it in every position.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `Literal::{String, Number, Boolean, Null}`.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): `Undefined`, appended last, for the typed layer's `T | undefined` test and the record read's fallback.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  /// `undefined`. Appended last (TW-11, typed index).
  Undefined,
}

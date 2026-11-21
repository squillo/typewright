//! `HandSpelling`: what a hand marker's `Ty::ts_type` returns.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A marker's TypeScript spelling, as its `ts_type` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandSpelling {
  /// `Some(TsType::Dom(DomInterface::<variant>))`.
  Dom(std::string::String),
  /// `None`: the marker cannot be written in a type annotation.
  Absent,
  /// Anything else.
  Other,
}

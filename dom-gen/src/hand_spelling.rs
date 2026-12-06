//! `HandSpelling`: what a hand marker's `Ty::ts_type` returns.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

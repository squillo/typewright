//! `HandSpelling`: what a hand marker's `Ty::spelling` returns.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `Lib`, appended last: a marker spelled through the generated `LibClass`, as `Document` and `EventTarget` now are.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `Absent` removed: every marker gives its `spelling`, so none answers `None`; the doc reads `spelling`.

/// A marker's TypeScript spelling, as its `spelling` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandSpelling {
  /// `Ok(Spelling::plain(TsType::Dom(DomInterface::<variant>)))`.
  Dom(std::string::String),
  /// Anything else.
  Other,
  /// `Ok(Spelling::plain(TsType::Dom(DomInterface::Lib(LibClass::<variant>))))`: a lib class the core's table does
  /// not name (`Document`, `EventTarget`).
  Lib(std::string::String),
}

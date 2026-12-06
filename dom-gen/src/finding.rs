//! `Finding`: one fact the agreement check compared, and what it proved about it.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A hand fact against the file's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
  /// The fact's name (`Element::contains owner`), the key a ledger entry names it by.
  pub fact: std::string::String,
  /// What the hand says, as text.
  pub hand: std::string::String,
  /// What the file says, as text.
  pub lib: std::string::String,
  /// Whether the two agree exactly (after the naming rule).
  pub agrees: bool,
  /// The kinds the check proved hold for this fact, if it does not agree.
  pub sound: std::vec::Vec<crate::deviation_kind::DeviationKind>,
}

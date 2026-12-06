//! `LedgerEntry`: one deviation the ledger accepts.
//!
//! An entry pins the hand's text and the file's text as the check renders them, so an entry stops matching the moment
//! either side changes: a hand marker edited without its entry is a failure, not a silent pass.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A `[[deviation]]` of `tests/deviations.toml`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerEntry {
  /// The fact it accepts.
  pub fact: std::string::String,
  /// Why the difference is sound, as a claim the check proves.
  pub kind: crate::deviation_kind::DeviationKind,
  /// The hand's text for the fact.
  pub hand: std::string::String,
  /// The file's text for the fact.
  pub lib: std::string::String,
  /// Why the hand differs, in prose.
  pub reason: std::string::String,
}

//! `Disagreement`: a way the hand, the file and the ledger fail to agree.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One failure of the agreement check.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Disagreement {
  /// A fact differs and no ledger entry names it.
  #[error("`{}`: the hand says `{}` and the file says `{}`, and no ledger entry names it", .0.fact, .0.hand, .0.lib)]
  Unledgered(crate::finding::Finding),
  /// A ledger entry names the fact, but pins texts that are no longer the hand's or the file's.
  #[error("`{}`: the ledger pins `{}` against `{}`, but the hand now says `{}` and the file `{}`", .entry.fact, .entry.hand, .entry.lib, .now.hand, .now.lib)]
  Changed {
    /// The entry.
    entry: crate::ledger_entry::LedgerEntry,
    /// The fact as it is now.
    now: crate::finding::Finding,
  },
  /// A ledger entry claims a kind the check cannot prove for the fact.
  #[error("`{}`: the ledger calls it {}, which the check cannot prove (it proves: {})", .entry.fact, .entry.kind.text(), .proved.iter().map(|kind| kind.text()).collect::<std::vec::Vec<_>>().join(", "))]
  Unsound {
    /// The entry.
    entry: crate::ledger_entry::LedgerEntry,
    /// The kinds the check does prove.
    proved: std::vec::Vec<crate::deviation_kind::DeviationKind>,
  },
  /// A ledger entry names a fact that agrees, or that the check does not have.
  #[error("`{}`: the ledger names a fact that agrees or does not exist", .0.fact)]
  Stale(crate::ledger_entry::LedgerEntry),
  /// Two ledger entries name one fact.
  #[error("`{0}`: the ledger names it twice")]
  Duplicate(std::string::String),
  /// A ledger entry has no reason.
  #[error("`{0}`: the ledger entry gives no reason")]
  NoReason(std::string::String),
}

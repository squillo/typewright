//! `LedgerFile`: the deviation ledger's TOML document.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// The whole ledger: its `[[deviation]]` entries and nothing else.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerFile {
  /// The entries, in file order.
  pub deviation: std::vec::Vec<crate::ledger_entry::LedgerEntry>,
}

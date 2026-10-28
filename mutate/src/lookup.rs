//! `Lookup`: what the ledger said when asked about a key.
//!
//! Three answers, kept apart on purpose. `Miss` is "nothing recorded". `Unreadable` is "something is there and it
//! cannot be believed" (damaged, edited, for another key, not a regular file, too large): it is treated like a
//! miss by the run but COUNTED and reported, because a ledger that is quietly rotting must be visible
//! (SQUILLO_BOOK ch15 §78). Only `Hit` serves a kill.
//!
//! Revision History
//! - 2026-10-28T00:20:00Z @AI(PRD-875-EXT P14 phase 3): NEW.

/// The ledger's answer for one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
  /// A valid record for exactly this key.
  Hit(crate::ledger_record::LedgerRecord),
  /// Nothing is recorded for this key.
  Miss,
  /// Something is recorded and it cannot be trusted; the reason is for the report.
  Unreadable(std::string::String),
}

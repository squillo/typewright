//! `PruneReason`: why `prune` would remove a ledger record.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Why a record is on the prune list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PruneReason {
  /// It could not be believed (damaged, edited, for another key, not a regular file, too large); the text is the reason.
  Unreadable(std::string::String),
  /// It is at least this many whole days old.
  Old {
    /// Its age in whole days.
    days: u64,
  },
}

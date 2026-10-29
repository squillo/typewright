//! `PruneReason`: why `prune` would remove a ledger record.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(PRD-875-EXT P14 phase 4): NEW.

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

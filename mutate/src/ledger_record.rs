//! `LedgerRecord`: one cached kill, as the ledger holds it.
//!
//! A record is a CLAIM that a run once happened and the judge named these tests (the design book ch15 §312, §401):
//! nothing in it proves the run, and a reader treats a hit as "served", never as "run". It carries its own key and
//! the base of its gate so a person can `cat` a file and see what it is, and so a prune can find the records of
//! trees that no longer exist.
//!
//! Revision History
//! - 2026-10-28T00:15:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A cached kill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerRecord {
  /// The mutant's key (`mutant_key`): the file is stored under it.
  pub key: crate::key::Key,
  /// The gate's base key (`gate_base`) the mutant was measured under.
  pub base: crate::key::Key,
  /// The mutant's label when it was recorded (for people; not part of the key).
  pub label: std::string::String,
  /// The tests that failed, as libtest named them (at least one).
  pub tests: std::vec::Vec<std::string::String>,
  /// When it was recorded, in seconds since the Unix epoch (for people; never part of a key).
  pub unix_seconds: u64,
}

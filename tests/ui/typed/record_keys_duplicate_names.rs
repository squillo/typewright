//! A key set's keys have distinct names: `record_keys!` with two keys of one name does not compile at `cargo check`.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW. Replaces, for a keyed record, the run-time `BuildError::DuplicateKey` of `Block::keyed_record`, which stays as the backstop of a key set whose seal was written by hand.

typewright::record_keys! {
  enum Score {
    A = "a",
    B = "b",
    Again = "a",
  }
}

fn main() {}

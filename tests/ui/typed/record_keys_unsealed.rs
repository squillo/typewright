//! `RecordKeys` is sealed: an `impl` written by hand, which `record_keys!` would have checked, does not compile.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

#[derive(Clone, Copy)]
enum Score {
  A,
}

impl typewright::rust::record_keys::RecordKeys for Score {
  const KEYS: &'static [(&'static str, Self)] = &[("a", Score::A)];

  fn position(self) -> usize {
    self as usize
  }
}

fn main() {}

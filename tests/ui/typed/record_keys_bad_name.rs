//! `record_keys!` refuses, at `cargo check`, a key named `__proto__`, one that is an HTML sink, and one that is no
//! identifier name.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW. Replaces, for a keyed record, the run-time `Print` and `Ident` refusals of `Block::keyed_record`, which stay as the backstop of a key set whose seal was written by hand.

typewright::record_keys! {
  enum Proto {
    Proto = "__proto__",
  }
}

typewright::record_keys! {
  enum Sink {
    Sink = "innerHTML",
  }
}

typewright::record_keys! {
  enum Dashed {
    Dashed = "a-b",
  }
}

fn main() {}

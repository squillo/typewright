//! A keyed record hands out its own keys only: `key` of a key from another key set does not compile.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW. Replaces the run-time `BuildError::UnknownKey` of a key the record was not declared with.

typewright::record_keys! {
  enum Score {
    A = "a",
    B = "b",
  }
}

typewright::record_keys! {
  enum Other {
    C = "c",
  }
}

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let one = b.number(1.0);
      let scores = b.keyed_record("scores", |key: Score| match key {
        Score::A | Score::B => one.clone(),
      })?;
      b.constant("copy", &scores.key(Other::C).get())?;
      Ok(())
    },
  );
}

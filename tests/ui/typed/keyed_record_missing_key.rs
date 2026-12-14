//! A keyed record takes a value for every key of its set: a closure whose `match` leaves a key out does not compile.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

typewright::record_keys! {
  enum Score {
    A = "a",
    B = "b",
  }
}

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let one = b.number(1.0);
      b.keyed_record("scores", |key: Score| match key {
        Score::A => one.clone(),
      })?;
      Ok(())
    },
  );
}

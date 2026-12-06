//! Test: carrying a checked slot out of the body of the check that proved it does not compile.
//! Justification: the check proves the index in bounds for its body only (the owner's rulings "All three" and "Write
//! only; reads guarded"); a slot kept for later could write after the proof no longer holds.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let a = b.string("a");
      let list = b.array(&a, &[])?;
      let items = b.constant("items", &list)?;
      let zero = b.number(0.0);
      let index = b.constant("index", &zero)?;
      let mut kept = std::option::Option::None;
      b.if_slot(&items, &index, |_, slot| {
        kept = std::option::Option::Some(slot);
        std::result::Result::Ok(())
      })?;
      if let std::option::Option::Some(slot) = kept {
        b.set_slot(slot, &a)?;
      }
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
// - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).

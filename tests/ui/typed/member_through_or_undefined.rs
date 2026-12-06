//! Test: calling a method on an array element read by a run-time index does not compile.
//! Justification: `items[i]` may be past the end, so its type is `Element | undefined`; like a nullable, it
//! offers no member at all until `guard_defined` narrows it.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let found = document.query_selector(&selector)?;
      let found = b.constant("found", &found)?;
      let element = b.guard_not_null(&found)?;
      let items = b.array(&element, &[])?;
      let zero = b.number(0.0);
      let _ = items.index(&zero).closest(&selector);
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
// - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).

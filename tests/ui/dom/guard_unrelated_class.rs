//! Test: narrowing an element lookup to an unrelated class does not compile.
//! Justification: `instanceof MouseEvent` on an `Element | null` can never succeed; the guard
//! requires the class to be a subtype of what the value may hold, so it can only NARROW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let _ =
        b.guard_instance_of::<_, typewright::rust::mouse_event::MouseEvent>(&maybe);
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
// - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
// - 2026-11-22T20:09:09Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors, on the owner's ruling "Move it to ui/dom"): moved from `tests/ui/typed/` to `tests/ui/dom/`, since with every area on rustc's help names the generated `Extends<UiEvent>` impl of `MouseEvent`, which the default leg does not compile; the program is unchanged.

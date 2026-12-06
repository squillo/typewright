//! Test: writing a read-only property does not compile.
//! Justification: a writable property has a `set_` method; a read-only one has none. `MouseEvent`'s
//! `button` is read-only, so the assignment has no constructor.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let zero = h.number(0.0);
          event.set_button(h, &zero)
        },
      )
    },
  );
}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
// - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).

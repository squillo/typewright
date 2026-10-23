//! Test: writing a read-only property does not compile.
//! Justification: a writable property has a `set_` method; a read-only one has none. `MouseEvent`'s
//! `button` is read-only, so the assignment has no constructor.

fn main() {
  let _ = squillo_tsgen::domain::typed::script::Script::iife(
    squillo_tsgen::domain::artifact::script_kind::ScriptKind::Classic,
    squillo_tsgen::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        squillo_tsgen::domain::typed::click::Click,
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

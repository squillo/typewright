//! Test: a click handler that expects a different event type does not compile.
//! Justification: the handler's parameter type is DERIVED from the event name (`Click` delivers a
//! `MouseEvent`), never typed by hand, so `(event: Element) => ...` on a click has no way to be written.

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
        |_h,
         _event: &squillo_tsgen::domain::typed::var::Var<
          '_,
          squillo_tsgen::domain::typed::element::Element,
        >| std::result::Result::Ok(()),
      )
    },
  );
}

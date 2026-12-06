//! Test: a `click` handler on a div that expects a `KeyboardEvent` does not compile.
//! Justification: on an `HTMLDivElement` the map gives `"click"` a `PointerEvent`, so the handler's parameter is
//! `<Click as EventIn<HtmlElementEventMap>>::Event`, DERIVED from the target and the key, and a handler of another
//! event has no way to be written.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("div");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let div = b.guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(&maybe)?;
      b.listen(
        &*div,
        typewright::rust::click::Click,
        "ev",
        false,
        |_h,
         _ev: &typewright::rust::var::Var<
          '_,
          typewright::rust::dom::ui_events::keyboard_event::KeyboardEvent,
        >| std::result::Result::Ok(()),
      )
    },
  );
}

// Revision History
// - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.

//! Test: `VisibilityChange`, a key of `Document`'s event map, is not a key a `div` listens for.
//! Justification: `HTMLElementEventMap` has no `"visibilitychange"`, so lib.dom.d.ts's keyed `addEventListener` does not
//! type that listener on a div (only the untyped string overload takes it, which `listen` does not offer); `listen`
//! asks `EventIn<HtmlElementEventMap>`, which only that map's own and inherited names implement.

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
      b.listen(&*div, typewright::rust::dom::events::VisibilityChange, "ev", false, |_, _| std::result::Result::Ok(()))
    },
  );
}

// Revision History
// - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.

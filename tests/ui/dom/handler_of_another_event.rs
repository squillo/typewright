//! Test: a handler of `KeyboardEvent` is not written where `onclick`'s handler of `PointerEvent` is wanted.
//! Justification: a click delivers a `PointerEvent`, which has no `key`, and TypeScript refuses the assignment; the
//! generated write's `Assignable<Nullable<Fn1<PointerEvent, TsVoid>>>` bound holds for that exact function only.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let div = b.guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(&maybe)?;
      let handler = b.void_arrow1::<typewright::rust::dom::ui_events::keyboard_event::KeyboardEvent, _>("ev", |_, _| std::result::Result::Ok(()))?;
      typewright::rust::dom::core::global_event_handlers::GlobalEventHandlersMembers::set_onclick(&*div, b, &handler)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-22T22:30:59Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.

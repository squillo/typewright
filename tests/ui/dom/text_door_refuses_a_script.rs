//! Test: `set_text_content` is not offered on an `HTMLScriptElement`.
//!
//! Revision History
//! - 2026-12-03T21:54:32Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Restore this compiler refusal.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(&document, typewright::rust::click::Click, "event", true, |h, event| {
        let raw = event.target()?;
        let target = h.constant("target", &raw)?;
        let script = h.guard_instance_of::<_, typewright::rust::dom::html::html_script_element::HtmlScriptElement>(&target)?;
        let words = h.string("alert(1)");
        script.set_text_content(h, &words)
      })
    },
  );
}

// Justification: a script element's text is its source, run once it is connected, so its content model is `RawText`
// (`CONTENT_MODELS`) and the door, on `TextContent` alone, is not offered. The script is a click's target narrowed
// by `instanceof`, so the writer's bound is the only one that fails.

// Revision History
// - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed text door (Recommended)"): NEW.
// - 2026-12-01T20:29:32Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): the door is bound on the element's content model, so the justification names it and the pin is the `ContentModel` bound; the program is unchanged.

//! Test: `insert_before` does not put a text node into a script element.
//!
//! Revision History
//! - 2026-12-05T02:29:02Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and "Typed content model (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let lookup = document.get_element_by_id(&b.string("code"))?;
      let found = b.constant("found", &lookup)?;
      let code = b.guard_instance_of::<_, typewright::rust::dom::html::html_script_element::HtmlScriptElement>(&found)?;
      let made = typewright::rust::dom::core::document::DocumentMembers::create_text_node(
        &*document,
        &b.string("alert(1)"),
      )?;
      let text = b.constant("text", &made)?;
      b.insert_before(&code, &text, None)
    },
  );
}

// Justification: a text node inside a script is the script's source; the script element is `RawText`, which admits
// nothing, so the door's `Admits` bound is the only one that fails.

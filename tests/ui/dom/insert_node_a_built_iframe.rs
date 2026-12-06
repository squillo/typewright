//! Test: `insert_node_at_end` does not put an iframe into a paragraph even when the script built it.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let lookup = b.document().get_element_by_id(&b.string("note"))?;
      let found = b.constant("found", &lookup)?;
      let note = b.guard_instance_of::<_, typewright::rust::dom::html::html_paragraph_element::HtmlParagraphElement>(&found)?;
      let frame = b.build_element("frame", typewright::rust::dom::tags::IFrameTag)?;
      b.insert_node_at_end(&note, &frame)
    },
  );
}

// Justification: an inserted iframe loads its page, so `HTMLIFrameElement` is not `Insertable`; the paragraph admits a
// built element only of an `Insertable` marker, so that bound is the only one that fails.

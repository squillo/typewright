//! Test: `insert_node_at_end` does not put a built span into a `style` element, a `RawText` parent.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sheet = b.build_element("sheet", typewright::rust::dom::tags::StyleTag)?;
      let span = b.build_element("span", typewright::rust::dom::tags::SpanTag)?;
      b.insert_node_at_end(&sheet.element(), &span)
    },
  );
}

// Justification: a style element's text is a style sheet, and `RawText` admits nothing; the span is an `Insertable`
// built element, so the parent's `AdmitsChild` bound is the only one that fails.

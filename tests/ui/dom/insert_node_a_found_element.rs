//! Test: `insert_node_at_end` does not put an element found in the page into a paragraph: only a built one.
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
      let other = b.document().get_element_by_id(&b.string("row"))?;
      let other = b.constant("other", &other)?;
      let row = b.guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(&other)?;
      b.insert_node_at_end(&note, &row)
    },
  );
}

// Justification: a div found in the page may hold a script that has not run (a clone of a template's content), and
// it would run once the div is connected; `AdmitsChild` admits a `Made` element only, so that bound is the only one
// that fails, though `HTMLDivElement` is `Insertable`.

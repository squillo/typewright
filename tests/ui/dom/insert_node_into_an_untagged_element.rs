//! Test: a found `HTMLElement` whose tag was not checked is not a parent of the node doors.
//!
//! Revision History
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let lookup = b.document().get_element_by_id(&b.string("holder"))?;
      let found = b.constant("found", &lookup)?;
      let holder = b.guard_not_null(&found)?;
      let span = b.build_element("span", typewright::rust::dom::tags::SpanTag)?;
      b.insert_node_at_end(&holder, &span)
    },
  );
}

// Justification: an `HTMLElement` may be a `noscript` or any other plain-HTMLElement tag, so it has no content
// model and no `ParentModel`; that bound is the only one that fails.

//! Test: a found `noscript`, checked by its tag, is not a parent of the node doors.
//!
//! Revision History
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let lookup = b.document().get_element_by_id(&b.string("fallback"))?;
      let found = b.constant("found", &lookup)?;
      let fallback = b.guard_tag::<_, typewright::rust::dom::tags::NoScriptTag>(&found)?;
      let span = b.build_element("span", typewright::rust::dom::tags::SpanTag)?;
      b.insert_node_at_end(&fallback, &span)
    },
  );
}

// Justification: a noscript's content is parsed as markup or as text depending on whether scripting is on, so
// `NoScriptTag` is not a `FlowTag` and its `Tagged` element has no `ParentModel`; that bound is the only one that
// fails.

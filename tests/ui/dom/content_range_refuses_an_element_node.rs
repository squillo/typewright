//! Test: `insert_node` on a range over a paragraph does not take an `HTMLSpanElement`.
//!
//! Revision History
//! - 2026-12-03T21:54:32Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Restore this compiler refusal.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let lookup = typewright::rust::dom::core::parent_node::ParentNodeMembers::query_selector(
        &*document,
        typewright::rust::dom::tags::PTag,
      )?;
      let found = b.constant("found", &lookup)?;
      let note = b.guard_not_null(&found)?;
      let range = b.content_range("range", &note)?;
      let made = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*document,
        typewright::rust::dom::tags::SpanTag,
      )?;
      let span = b.constant("span", &made)?;
      range.insert_node(b, &span)
    },
  );
}

// Justification: `TextContent` admits a text node alone (`Admits<Text>`): an element's subtree is not in its type, and
// a span may hold a script (a clone of a template's content holds scripts that have not run), which runs once the
// span is connected. With one impl, rustc reads the node's type as `Text`, so the span is the mismatched argument.

// Revision History
// - 2026-12-01T20:29:32Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): NEW.

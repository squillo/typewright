//! Test: `content_range` is not offered over the contents of an `HTMLTableElement`.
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
        typewright::rust::dom::tags::TableTag,
      )?;
      let found = b.constant("found", &lookup)?;
      let table = b.guard_not_null(&found)?;
      let _range = b.content_range("range", &table)?;
      std::result::Result::Ok(())
    },
  );
}

// Justification: a table's children are elements only (a caption, column groups, row groups and rows), so its content
// model is `ChildrenOnly` (`CONTENT_MODELS`), which admits no text node, and a range over its contents is refused.
// The table is found by its tag key and guarded non-null, so the range's bound is the only one that fails.

// Revision History
// - 2026-12-01T20:29:32Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): NEW.

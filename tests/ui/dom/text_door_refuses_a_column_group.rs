//! Test: `set_text_content` is not offered on a `colgroup`, an `HTMLTableColElement`.
//!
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
        typewright::rust::dom::tags::ColGroupTag,
      )?;
      let found = b.constant("found", &lookup)?;
      let columns = b.guard_not_null(&found)?;
      let words = b.string("x");
      columns.set_text_content(b, &words)
    },
  );
}

// Justification: `HTMLTableColElement` is the interface of `col`, a void element, and of `colgroup`, whose children
// are `col` elements; an interface shared by several tags takes the strictest of them, so its content model is
// `NoContent` (`CONTENT_MODELS`) and the door, on `TextContent` alone, is not offered. The column group is found by
// its tag key and guarded non-null, so the writer's bound is the only one that fails.

// Revision History
// - 2026-12-01T20:29:32Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW.

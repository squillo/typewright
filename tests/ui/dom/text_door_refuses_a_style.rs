//! Test: `set_text_content` is not offered on an `HTMLStyleElement`.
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
        typewright::rust::dom::tags::StyleTag,
      )?;
      let found = b.constant("found", &lookup)?;
      let style = b.guard_not_null(&found)?;
      let words = b.string("body { display: none }");
      style.set_text_content(b, &words)
    },
  );
}

// Justification: a style element's text is a style sheet, CSS that can restyle the page and read attribute values out,
// so its content model is `RawText` (`CONTENT_MODELS`) and the door, on `TextContent` alone, is not offered. The
// style is found by its tag key and guarded non-null, so the writer's bound is the only one that fails.

// Revision History
// - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed text door (Recommended)"): NEW.
// - 2026-12-01T20:29:32Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): the door is bound on the element's content model, so the justification names it and the pin is the `ContentModel` bound; the program is unchanged.

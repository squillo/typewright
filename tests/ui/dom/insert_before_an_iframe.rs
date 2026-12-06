//! Test: `insert_before` does not put an iframe, an element whose insertion loads and runs a page, into a paragraph.
//!
//! Revision History
//! - 2026-12-05T02:29:02Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and "Typed content model (Recommended)"): NEW.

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
      let found = b.constant("note", &lookup)?;
      let note = b.guard_not_null(&found)?;
      let made = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*document,
        typewright::rust::dom::tags::IFrameTag,
      )?;
      let frame = b.constant("frame", &made)?;
      b.insert_before(&note, &frame, None)
    },
  );
}

// Justification: an inserted iframe loads its page, and any element may hold a script that runs, once it is
// connected, so no content model admits an element. The paragraph is `TextContent`, which admits only a text node, so
// the door's `Admits` bound fixes the node's type to `Text` and the iframe is refused as a mismatched type.

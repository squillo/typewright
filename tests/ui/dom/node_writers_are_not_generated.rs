//! Test: the ten generated node writers of `NODE_WRITERS` are not generated: `Range`'s `insert_node` and
//!
//!
//!
//!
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
      let words = b.string("<b>x</b>");
      let range = b.constant(
        "range",
        &typewright::rust::dom::core::document::DocumentMembers::create_range(&*document)?,
      )?;
      let text = b.constant(
        "text",
        &typewright::rust::dom::core::document::DocumentMembers::create_text_node(&*document, &words)?,
      )?;
      let fragment = b.constant(
        "fragment",
        &typewright::rust::dom::core::document::DocumentMembers::create_document_fragment(&*document)?,
      )?;
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let found = b.constant("found", &lookup)?;
      let element = b.guard_not_null(&found)?;
      let tables = typewright::rust::dom::core::parent_node::ParentNodeMembers::query_selector(
        &*document,
        typewright::rust::dom::tags::TableTag,
      )?;
      let maybe_table = b.constant("maybeTable", &tables)?;
      let table = b.guard_not_null(&maybe_table)?;
      let anchors = typewright::rust::dom::core::parent_node::ParentNodeMembers::query_selector(
        &*document,
        typewright::rust::dom::tags::ATag,
      )?;
      let maybe_anchor = b.constant("maybeAnchor", &anchors)?;
      let anchor = b.guard_not_null(&maybe_anchor)?;
      let place = b.string("afterbegin");
      typewright::rust::dom::core::range::RangeMembers::insert_node(&*range, b, &text)?;
      typewright::rust::dom::core::range::RangeMembers::surround_contents(&*range, b, &element)?;
      typewright::rust::dom::core::document_fragment::DocumentFragmentMembers::set_text_content(&*fragment, b, &words)?;
      typewright::rust::dom::core::element::ElementMembers::insert_adjacent_element(&*element, &place, &element)?;
      typewright::rust::dom::core::parent_node::ParentNodeMembers::move_before(&*element, b, &text, &text)?;
      typewright::rust::dom::core::document::DocumentMembers::set_body(&*document, b, &element)?;
      typewright::rust::dom::html::html_table_element::HtmlTableElementMembers::set_caption(&*table, b, &element)?;
      typewright::rust::dom::html::html_table_element::HtmlTableElementMembers::set_t_head(&*table, b, &element)?;
      typewright::rust::dom::html::html_table_element::HtmlTableElementMembers::set_t_foot(&*table, b, &element)?;
      typewright::rust::dom::html::html_anchor_element::HtmlAnchorElementMembers::set_text(&*anchor, b, &words)?;
      std::result::Result::Ok(())
    },
  );
}

// `surround_contents`, `DocumentFragment`'s `set_text_content`, `Element`'s `insert_adjacent_element`, `ParentNode`'s
// `move_before`, `Document`'s `set_body`, `HTMLTableElement`'s `set_caption`, `set_t_head` and `set_t_foot`, and
// `HTMLAnchorElement`'s `set_text`.
// Justification: each inserts a node, or writes text, into a parent whose content model no type holds (a generated
// `Range` may point into a `<script>`, a fragment's text goes wherever the fragment is inserted, and an anchor is
// transparent), so each is in `dom-gen/exclusions.toml` (the owner's rulings "Typed content model (Recommended)" and
// "Type Range now"); the typed writers are the typed `Range`'s `insert_node` and the text door.
// - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.

// Revision History
// - 2026-12-01T20:29:32Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Typed content model (Recommended)" and "Type Range now"): NEW.

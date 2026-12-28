//! A typed program that inserts markup-like text into a paragraph through a typed range, shared by the byte pin and
//! corpus pair (`tests/suite/dom_members.rs`) and the Boa vector (`harness/tests/suite/vectors.rs`).
//!
//! It finds the paragraph by its tag key, guards it non-null, makes a typed `Range` over its contents (a paragraph's
//! content model is `TextContent`), makes a text node of `<b>x</b>` and inserts it; the text must stay text.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Type Range now" and "Typed content model (Recommended)"): NEW.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Exercise a second insert after detaching the selection.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

pub fn program(
  detach: bool,
) -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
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
      let range = b.content_range("range", &note)?;
      let markup = b.string("<b>x</b>");
      let made = typewright::rust::dom::core::document::DocumentMembers::create_text_node(
        &*document, &markup,
      )?;
      let text = b.constant("text", &made)?;
      range.insert_node(b, &text)?;
      if detach {
        let lookup = typewright::rust::dom::core::parent_node::ParentNodeMembers::query_selector(
          &*document,
          typewright::rust::dom::tags::DivTag,
        )?;
        let wrapper = b.constant("wrapper", &lookup)?;
        let wrapper = b.guard_not_null(&wrapper)?;
        wrapper.set_text_content(b, &b.string("after"))?;
        let second = typewright::rust::dom::core::document::DocumentMembers::create_text_node(
          &*document,
          &b.string("second"),
        )?;
        range.insert_node(b, &second)?;
      }
      Ok(())
    },
  )
}

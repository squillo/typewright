//! A typed program that appends a text node to a paragraph and then inserts another before it, through the
//! content-model door `Block::insert_before`; shared by the byte pin and corpus pair (`tests/suite/dom_members.rs`)
//! and the Boa vector (`harness/tests/suite/vectors.rs`).
//!
//! Revision History
//! - 2026-12-05T02:28:42Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and "Typed content model (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

pub fn program() -> std::result::Result<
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
      let made = typewright::rust::dom::core::document::DocumentMembers::create_text_node(
        &*document,
        &b.string("end"),
      )?;
      let end = b.constant("end", &made)?;
      b.insert_before(&note, &end, None)?;
      let made = typewright::rust::dom::core::document::DocumentMembers::create_text_node(
        &*document,
        &b.string("<b>mid</b>"),
      )?;
      let mid = b.constant("mid", &made)?;
      b.insert_before(&note, &mid, Some(&end))
    },
  )
}

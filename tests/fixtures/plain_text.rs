//! A typed program that writes text to two elements the typed text door admits, a paragraph and a span, shared by the
//! byte pin and corpus pair (`tests/suite/dom_members.rs`) and the Boa vector (`harness/tests/suite/vectors.rs`).
//!
//! It finds each element by its tag key, guards it non-null, and writes its text with `set_text_content`; the
//! paragraph's text is markup-like (`<b>x</b>`), which the write must keep as text.
//!
//! Revision History
//! - 2026-12-01T01:55:17Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed text door (Recommended)"): NEW.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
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
      let found = b.constant("greeting", &lookup)?;
      let greeting = b.guard_not_null(&found)?;
      let markup = b.string("<b>x</b>");
      greeting.set_text_content(b, &markup)?;
      let lookup = typewright::rust::dom::core::parent_node::ParentNodeMembers::query_selector(
        &*document,
        typewright::rust::dom::tags::SpanTag,
      )?;
      let found = b.constant("state", &lookup)?;
      let state = b.guard_not_null(&found)?;
      let saved = b.string("saved");
      state.set_text_content(b, &saved)
    },
  )
}

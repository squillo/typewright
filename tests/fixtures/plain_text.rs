//! A typed program that writes text to two elements the typed text door admits, a paragraph and a span, shared by the
//! byte pin and corpus pair (`tests/suite/dom_members.rs`) and the Boa vector (`harness/tests/suite/vectors.rs`).
//!
//! It finds each element by its tag key, guards it non-null, and writes its text with `set_text_content`; the
//! paragraph's text is markup-like (`<b>x</b>`), which the write must keep as text.
//!
//! Revision History
//! - 2026-12-01T01:55:17Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Typed text door (Recommended)"): NEW.
//! - 2026-12-03T20:38:38Z @AI(PRD-875-EXT G3, on Scott's ruling "Typed content model (Recommended)"): Integrate content-model checks.

pub fn program() -> std::result::Result<
  typewright::domain::ts_module::module::TsModule,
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

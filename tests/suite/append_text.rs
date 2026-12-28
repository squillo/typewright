//! Append a fresh text node to a text-bearing element.
//!
//! Revision History
//! - 2026-12-03T21:03:33Z @AI(typewright-v1 G10, on the owner's ruling "Right after the model (Recommended)"): Append only text admitted by the receiver.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

#[test]
fn a_paragraph_appends_markup_as_one_text_node() -> Result<(), Box<dyn std::error::Error>> {
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let found = b.document().get_element_by_id(&b.string("message"))?;
      let target = b.constant("target", &found)?;
      let target = b.guard_instance_of::<_,typewright::rust::dom::html::html_paragraph_element::HtmlParagraphElement>(&target)?;
      target.append_text(b, &b.string("<b>literal</b>"))
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  assert!(
    artifact
      .ts()
      .contains("target.appendChild(document.createTextNode('<b>literal</b>'));")
  );
  crate::corpus_typed::emit_typed("typed_append_text", module.module())?;
  Ok(())
}

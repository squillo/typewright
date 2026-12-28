//! Construct a detached, labelled native button.
//!
//! Revision History
//! - 2026-12-03T21:35:39Z @AI(typewright-v1 accessible construction, on the owner's ruling "Right after the model (Recommended)"): Require a nonblank label when constructing a native button.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

#[test]
fn construction_requires_label_text_and_sets_the_native_button_type()
-> Result<(), Box<dyn std::error::Error>> {
  type Label = typewright::rust::button_label::ButtonLabel;
  for blank in ["", " ", "\t\n", "\u{a0}"] {
    assert!(Label::new(blank).is_none());
  }
  let label = Label::new(" Save <draft> ").unwrap();
  assert_eq!(label.text(), " Save <draft> ");
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      b.named_button("save", &label)?;
      Ok(())
    },
  )?;
  let art = typewright::domain::compile_native::compile_native(module.module());
  assert!(art.ts().contains(
    "const save = document.createElement('button');
  save.setAttribute('type', 'button');
  save.textContent = ' Save <draft> ';"
  ));
  crate::corpus_typed::emit_typed("typed_named_button", module.module())?;
  Ok(())
}

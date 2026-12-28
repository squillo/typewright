//! Pin the typed button and checkbox programs.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Pin the typed button and checkbox programs.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

// Typed native button fixture.
#[path = "../fixtures/accessible_button.rs"]
mod button;
// Typed custom checkbox fixture.
#[path = "../fixtures/accessible_checkbox.rs"]
mod checkbox;

#[test]
fn both_programs_print_and_enter_the_typed_corpus() -> Result<(), Box<dyn std::error::Error>> {
  for (name, module, expected) in [
    (
      "accessible_button",
      button::program()?,
      [
        include_str!("../fixtures/controls/accessible_button.ts.snap"),
        include_str!("../fixtures/controls/accessible_button.js.snap"),
        include_str!("../fixtures/controls/accessible_button.audit.ts.snap"),
      ],
    ),
    (
      "accessible_checkbox",
      checkbox::program()?,
      [
        include_str!("../fixtures/controls/accessible_checkbox.ts.snap"),
        include_str!("../fixtures/controls/accessible_checkbox.js.snap"),
        include_str!("../fixtures/controls/accessible_checkbox.audit.ts.snap"),
      ],
    ),
  ] {
    let artifact = typewright::domain::compile_native::compile_native(module.module());
    assert_eq!(
      [artifact.ts(), artifact.js(), artifact.audit_ts()],
      expected,
      "{name}"
    );
    crate::corpus_typed::emit_typed(name, module.module())?;
  }
  Ok(())
}

#[test]
fn literal_names_keep_display_text_and_refuse_whitespace() {
  type Label = typewright::rust::button_label::ButtonLabel;
  for blank in ["", " \t\n", "\u{85}", " \u{feff} \u{feff}"] {
    assert!(Label::new(blank).is_none());
  }
  assert_eq!(Label::new("  <save> ").unwrap().text(), "  <save> ");
}

#[test]
fn closed_label_and_description_bindings_are_refused_before_emitting_any_subtree()
-> Result<(), typewright::error::build_error::BuildError> {
  for description in [false, true] {
    typewright::rust::script::Script::iife(
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
      typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut escaped = None;
        b.if_(&b.boolean(true), |inner| {
          let value = inner.constant("inside", &inner.string("value"))?;
          escaped = Some(typewright::rust::control_text::ControlText::Dynamic(
            (*value).clone(),
          ));
          Ok(())
        })?;
        let escaped = escaped.unwrap();
        let control = if description {
          typewright::rust::control::Control::checkbox(
            typewright::rust::control_text::ControlText::Dynamic(b.string("name")),
            true,
          )
          .described_by(escaped)
        } else {
          typewright::rust::control::Control::button(escaped)
        };
        assert_eq!(
          control.append_to_body(b),
          Err(typewright::error::build_error::BuildError::OutOfScope {
            ident: "inside".to_owned()
          })
        );
        Ok(())
      },
    )
    .map(|module| {
      assert!(
        !typewright::domain::compile_native::compile_native(module.module())
          .js()
          .contains("createElement")
      )
    })?;
  }
  Ok(())
}

#[test]
fn a_checked_checkbox_starts_true() -> Result<(), typewright::error::build_error::BuildError> {
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      typewright::rust::control::Control::checkbox(
        typewright::rust::control_text::ControlText::Dynamic(b.string("On")),
        true,
      )
      .append_to_body(b)
    },
  )?;
  assert!(
    typewright::domain::compile_native::compile_native(module.module())
      .js()
      .contains("setAttribute('aria-checked', 'true')")
  );
  Ok(())
}

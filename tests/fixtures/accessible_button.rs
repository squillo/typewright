//! Typed program for the accessible button.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Typed program for the accessible button.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

pub fn program()
-> Result<typewright::rust::program::Program, typewright::error::build_error::BuildError> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      type Text<'s> = typewright::rust::control_text::ControlText<'s>;
      let label = typewright::rust::button_label::ButtonLabel::new(" Save <draft> ").unwrap();
      typewright::rust::control::Control::button(Text::Literal(label)).append_to_body(b)
    },
  )
}

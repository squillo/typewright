//! Typed program for the accessible button.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "BOTH IN PARALLEL"): Typed program for the accessible button.

pub fn program() -> Result<
  typewright::domain::ts_module::module::TsModule,
  typewright::error::build_error::BuildError,
> {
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

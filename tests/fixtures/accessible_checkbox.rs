//! Typed program for the accessible checkbox.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Typed program for the accessible checkbox.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub fn program() -> Result<
  typewright::domain::ts_module::module::TsModule,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      type Text<'s> = typewright::rust::control_text::ControlText<'s>;
      let source = b.constant("source", &b.document().query_selector(&b.string("body"))?)?;
      let source = b.guard_not_null(&source)?;
      let name = b.constant("nameText", &source.get_attribute(&b.string("data-name"))?)?;
      let name = b.guard_not_null(&name)?;
      let detail = b.constant(
        "detailText",
        &source.get_attribute(&b.string("data-description"))?,
      )?;
      let detail = b.guard_not_null(&detail)?;
      typewright::rust::control::Control::checkbox(Text::Dynamic((*name).clone()), false)
        .labelled_by()
        .described_by(Text::Dynamic((*detail).clone()))
        .append_to_body(b)
    },
  )
}

//! A `Binding` printed: its checked name, then its annotation slot.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). Used by a `const` or `let`
//! declaration (`stmt_printer`) and by an arrow's parameters (`expr_printer`), so a declared name
//! prints one way wherever it is declared. The annotation is `annotation_printer`'s erasable slot.
//!
//! Revision History
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): NEW leaf, one item per file:
//!   `print_binding` moved here from `printer.rs`, code unchanged.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): the name is written by `ScriptWriter::name` (a `Name`, ASCII or Unicode).
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_binding` writes a binding in any vocabulary; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-29T19:24:24Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): select the audit binding slot at the shared printer.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes a binding: its name, then its annotation in the TypeScript projection.
pub(crate) fn print_binding<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  binding: &crate::domain::ts_module::binding::Binding<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.name(binding.name());
  crate::domain::ts_module::annotation_printer::print_annotation(
    writer,
    if projection == crate::domain::ts_module::projection::Projection::AuditTypeScript {
      binding.audit_annotation()
    } else {
      binding.annotation()
    },
    projection,
  );
}

#[cfg(test)]
mod tests {
  /// `binding` printed alone in `projection`.
  fn printed(
    binding: &crate::domain::ts_module::binding::Binding,
    projection: crate::domain::ts_module::projection::Projection,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    super::print_binding(&mut writer, binding, projection);
    writer.finish()
  }

  #[test]
  fn a_binding_prints_its_name_and_its_annotation_only_in_typescript() {
    // Test: `event: MouseEvent` in TypeScript and `event` in JavaScript; an untyped binding prints
    // `event` in both.
    // Justification: the name is the same in both projections; only the annotation slot is erased.
    let name = match crate::domain::js_literal::js_ident::JsIdent::new("event") {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let typed = crate::domain::ts_module::binding::Binding::typed(
      name.clone(),
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::MouseEvent,
      ),
    );
    let untyped = crate::domain::ts_module::binding::Binding::untyped(name);
    let typescript = crate::domain::ts_module::projection::Projection::TypeScript;
    let javascript = crate::domain::ts_module::projection::Projection::JavaScript;
    std::assert_eq!(printed(&typed, typescript), "event: MouseEvent");
    std::assert_eq!(printed(&typed, javascript), "event");
    std::assert_eq!(printed(&untyped, typescript), "event");
    std::assert_eq!(printed(&untyped, javascript), "event");
  }
}

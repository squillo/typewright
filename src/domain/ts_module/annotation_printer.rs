//! The erasable `: Type` slot: an annotation in the TypeScript projection, nothing in JavaScript.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). `print_annotation` is the one
//! projection test for an annotation, used by a `Binding` (`binding_printer`) and by an arrow's
//! return (`expr_printer`), so erasing annotations is exactly emptying this slot. The type itself is
//! spelled by `type_printer::print_type`.
//!
//! Revision History
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): NEW leaf, one item per file:
//!   `print_annotation` and its test moved here from `type_printer.rs`, code unchanged.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_annotation` writes a type in any vocabulary; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `: Type` for a present annotation in the TypeScript projection, and nothing otherwise.
pub(crate) fn print_annotation<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  annotation: std::option::Option<&crate::domain::ts_module::types::TsType<V>>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  if !crate::domain::ts_module::projection::Projection::prints_types(projection) {
    return;
  }
  if let std::option::Option::Some(ty) = annotation {
    writer.token(crate::domain::ts_module::token::Token::Colon);
    writer.space();
    crate::domain::ts_module::type_printer::print_type(writer, ty);
  }
}

#[cfg(test)]
mod tests {
  /// `annotation` printed alone in `projection`.
  fn annotated(
    annotation: std::option::Option<&crate::domain::ts_module::types::TsType>,
    projection: crate::domain::ts_module::projection::Projection,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    super::print_annotation(&mut writer, annotation, projection);
    writer.finish()
  }

  #[test]
  fn an_annotation_prints_only_in_typescript_and_only_when_present() {
    // Test: `: HTMLVideoElement | null` in TypeScript; nothing in JavaScript; nothing for `None`.
    // Justification: this slot is the annotation erasure; JavaScript must keep no `:` and no type.
    let ty = crate::domain::ts_module::types::TsType::or_null(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
      ),
    );
    let typescript = crate::domain::ts_module::projection::Projection::TypeScript;
    let javascript = crate::domain::ts_module::projection::Projection::JavaScript;
    std::assert_eq!(
      annotated(std::option::Option::Some(&ty), typescript),
      ": HTMLVideoElement | null"
    );
    std::assert_eq!(annotated(std::option::Option::Some(&ty), javascript), "");
    std::assert_eq!(annotated(std::option::Option::None, typescript), "");
  }
}

//! A return annotation printed: `: T` after a parameter list, in the TypeScript projection only.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). A return type is the one annotation that an
//! arrow's own `=>` follows, so a function type there is written in parentheses, `(): (() => void) => { … }`, and
//! the parser is never asked where the return type ends. A function declaration's return type is grouped by the
//! same rule, so there is one. Every other type prints through `type_printer` unchanged.
//!
//! Revision History
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): NEW leaf.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_return_annotation` writes a type in any vocabulary; no printed byte changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): a function type with a rest parameter (`TsType::FunctionWithRest`, G25) is grouped as `FunctionOf` is; no existing byte changes.

/// Writes `: returns` (a function type in parentheses) in the TypeScript projection; nothing in the
/// JavaScript projection or when there is no return type.
pub(crate) fn print_return_annotation<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  returns: std::option::Option<&crate::domain::ts_module::types::TsType<V>>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  if !crate::domain::ts_module::projection::Projection::prints_types(projection) {
    return;
  }
  let std::option::Option::Some(ty) = returns else {
    return;
  };
  let grouped = std::matches!(
    ty,
    crate::domain::ts_module::types::TsType::FunctionOf { .. }
      | crate::domain::ts_module::types::TsType::FunctionWithRest { .. }
  );
  writer.token(crate::domain::ts_module::token::Token::Colon);
  writer.space();
  if grouped {
    writer.token(crate::domain::ts_module::token::Token::OpenParen);
  }
  crate::domain::ts_module::type_printer::print_type(writer, ty);
  if grouped {
    writer.token(crate::domain::ts_module::token::Token::CloseParen);
  }
}

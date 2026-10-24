//! The house IIFE printed: `(function () {` … `})();`, without a trailing line break.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). Two callers share it so the wrapper is
//! one piece of code: `print_module` for the house IIFE form, and `module_item_printer` for a
//! `ModuleItem::Run`. The body is a block (`block_printer`), so a `return` inside is valid.
//!
//! Revision History
//! - 2026-10-23T18:41:00Z @AI(PRD-875-EXT P1): NEW leaf, one item per file: the wrapper moved out of
//!   `print_module` (bytes unchanged, the existing module tests pin them) so `Run` reuses it.

/// Writes `(function () { body })();` (no line break after it).
pub(crate) fn print_iife(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  body: &[crate::domain::ts_module::stmt::Stmt],
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  writer.token(crate::domain::ts_module::token::Token::Function);
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.space();
  crate::domain::ts_module::block_printer::print_block(writer, body, projection);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.token(crate::domain::ts_module::token::Token::Semicolon);
}

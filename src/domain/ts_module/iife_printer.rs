//! The house IIFE printed: `(function () {` … `})();`, without a trailing line break.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). Two callers share it so the wrapper is
//! one piece of code: `print_module` for the house IIFE form, and `module_item_printer` for a
//! `ModuleItem::Run`. The body is a block (`block_printer`), so a `return` inside is valid; `print_module`
//! leads it with the script's Trusted Types wrapper when the script writes a sink.
//!
//! Revision History
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): NEW leaf, one item per file: the wrapper moved out of
//!   `print_module` (bytes unchanged, the existing module tests pin them) so `Run` reuses it.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): the body is in any vocabulary, and `lead`, a Page statement, opens it (`block_printer::print_led_block`); no printed byte changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `(function () { lead body })();` (no line break after it).
pub(crate) fn print_iife<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  lead: std::option::Option<&crate::domain::ts_module::stmt::Stmt>,
  body: &[crate::domain::ts_module::stmt::Stmt<V>],
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  writer.token(crate::domain::ts_module::token::Token::Function);
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.space();
  crate::domain::ts_module::block_printer::print_led_block(writer, lead, body, projection);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.token(crate::domain::ts_module::token::Token::Semicolon);
}

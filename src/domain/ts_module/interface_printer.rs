//! An interface declaration printed: `interface Name {`, one member per line (`name: T;` or `name?: T;`), then
//! `}`; `interface Name {}` when it has none.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). The member's type is the type printer's, so a
//! `<` in it is spaced as every `<` is. The declaration prints in the TypeScript projection only; the module item
//! printer leaves it out of the JavaScript.
//!
//! Revision History
//! - 2026-11-19T03:57:44Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): NEW leaf.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_interface` writes an interface in any vocabulary; no printed byte changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `interface name { … }`, without a line break after the closing brace.
pub(crate) fn print_interface<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  declared: &crate::domain::ts_module::interface_decl::InterfaceDecl<V>,
) {
  writer.token(crate::domain::ts_module::token::Token::Interface);
  writer.space();
  writer.ident(declared.name().ident());
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::OpenBrace);
  if declared.members().is_empty() {
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    return;
  }
  writer.newline();
  writer.indent();
  for member in declared.members() {
    writer.member_name(&member.name);
    if member.optional {
      writer.token(crate::domain::ts_module::token::Token::Question);
    }
    writer.token(crate::domain::ts_module::token::Token::Colon);
    writer.space();
    crate::domain::ts_module::type_printer::print_type(writer, &member.ty);
    writer.token(crate::domain::ts_module::token::Token::Semicolon);
    writer.newline();
  }
  writer.dedent();
  writer.token(crate::domain::ts_module::token::Token::CloseBrace);
}

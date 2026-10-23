//! A block printed: `{}` when empty, otherwise one statement per line one level deeper.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). Every body is a block: the module's
//! IIFE (`printer`), an arrow's body (`expr_printer`), an `if`'s branches and a nested block
//! (`stmt_printer`), so a body prints one way wherever it appears. Each statement is
//! `stmt_printer::print_stmt`'s; this function owns the braces, the line breaks and the indent.
//!
//! Revision History
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): NEW leaf, one item per file:
//!   `print_block` moved here from `printer.rs`, code unchanged.

/// Writes a block: `{}` when empty, otherwise each statement on its own line one level deeper.
pub(crate) fn print_block(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  stmts: &[crate::domain::ts_module::stmt::Stmt],
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenBrace);
  if stmts.is_empty() {
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    return;
  }
  writer.newline();
  writer.indent();
  for stmt in stmts {
    crate::domain::ts_module::stmt_printer::print_stmt(writer, stmt, projection);
    writer.newline();
  }
  writer.dedent();
  writer.token(crate::domain::ts_module::token::Token::CloseBrace);
}

#[cfg(test)]
mod tests {
  /// `stmts` printed as a block in `projection`.
  fn printed(
    stmts: &[crate::domain::ts_module::stmt::Stmt],
    projection: crate::domain::ts_module::projection::Projection,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
    );
    super::print_block(&mut writer, stmts, projection);
    writer.finish()
  }

  #[test]
  fn an_empty_block_is_inline_and_a_body_is_expanded() {
    // Test: no statements print `{}`; two statements print one per line, indented once, with the
    // closing brace back at the opening line's indent.
    // Justification: the house layout; every byte pin above a block depends on it.
    let bare = crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None);
    let projection = crate::domain::ts_module::projection::Projection::JavaScript;
    std::assert_eq!(printed(&[], projection), "{}");
    std::assert_eq!(
      printed(&[bare.clone(), bare], projection),
      "{\n  return;\n  return;\n}"
    );
  }
}

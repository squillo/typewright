//! A block printed: `{}` when empty, otherwise one statement per line one level deeper.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). Every body is a block: the module's
//! IIFE (`printer`), an arrow's body (`expr_printer`), an `if`'s branches and a nested block
//! (`stmt_printer`), so a body prints one way wherever it appears. Each statement is
//! `stmt_printer::print_stmt`'s; this function owns the braces, the line breaks and the indent.
//!
//! A block may be LED by one statement in `Page` before its own: the script's Trusted Types wrapper
//! (`trusted_types_prelude`), which a house IIFE and a sink write with no wrapper in scope open with. The
//! wrapper holds no host position, so it is built once, in `Page`, and leads a body in any vocabulary.
//!
//! Revision History
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): NEW leaf, one item per file:
//!   `print_block` moved here from `printer.rs`, code unchanged.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_block` prints a body in any vocabulary, through `print_led_block`, which a Page statement may lead; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-03T21:20:23Z @AI(typewright-v1 G7, on the owner's ruling "Local, first in IIFE (Recommended)"): Carry local data declarations through both projections.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes a block: `{}` when empty, otherwise each statement on its own line one level deeper.
pub(crate) fn print_block<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  stmts: &[crate::domain::ts_module::stmt::Stmt<V>],
  projection: crate::domain::ts_module::projection::Projection,
) {
  print_led_block(writer, std::option::Option::None, stmts, projection)
}

/// Writes a block as `print_block` does, with `lead`, when there is one, on its first line: a block with a lead
/// is never empty.
pub(crate) fn print_led_block<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  lead: std::option::Option<&crate::domain::ts_module::stmt::Stmt>,
  stmts: &[crate::domain::ts_module::stmt::Stmt<V>],
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenBrace);
  let mut shown = stmts
    .iter()
    .filter(|stmt| {
      projection.prints_types()
        || !matches!(
          stmt,
          crate::domain::ts_module::stmt::Stmt::LocalInterface(_)
            | crate::domain::ts_module::stmt::Stmt::LocalAlias(_)
        )
    })
    .peekable();
  if lead.is_none() && shown.peek().is_none() {
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    return;
  }
  writer.newline();
  writer.indent();
  if let std::option::Option::Some(first) = lead {
    crate::domain::ts_module::stmt_printer::print_stmt(writer, first, projection);
    writer.newline();
  }
  for stmt in shown {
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
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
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

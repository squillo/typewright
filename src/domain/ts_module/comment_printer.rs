//! The comment printer: one `Comment` as `/* text */`, or as one ` * line` per line.
//!
//! Every line goes through the one comment encoder, so the printed comment is exactly as many lines
//! as the model holds, and no line can close the comment or carry an HTML script-data hazard. The
//! delimiters are fixed spellings; an empty line of a several-line comment prints a bare ` *`, with no
//! trailing space.
//!
//! Revision History
//! - 2026-11-15T01:55:00Z @AI(typewright-v1 TW-11 S1, L11): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `comment` at the writer's position; it does not end the last line.
pub(crate) fn print_comment(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  comment: &crate::domain::ts_module::comment::Comment,
) {
  let doc = comment.style == crate::domain::ts_module::comment::CommentStyle::Doc;
  if comment.rest.is_empty() {
    let open = match doc {
      true => "/** ",
      false => "/* ",
    };
    writer.comment_line(open, &comment.first, " */");
    return;
  }
  writer.fixed(match doc {
    true => "/**",
    false => "/*",
  });
  writer.newline();
  for line in comment.lines() {
    match line.is_empty() {
      true => writer.fixed(" *"),
      false => writer.comment_line(" * ", line, ""),
    }
    writer.newline();
  }
  writer.fixed(" */");
}

#[cfg(test)]
mod tests {
  fn printed(
    comment: &crate::domain::ts_module::comment::Comment,
    depth: usize,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    for _ in 0..depth {
      writer.indent();
    }
    super::print_comment(&mut writer, comment);
    writer.finish()
  }

  #[test]
  fn one_line_prints_inline_in_each_style() {
    // Test: a block and a doc comment of one line print between padded delimiters; empty text keeps both pads.
    // Justification: these bytes are what the oracle reads back; the pads are the printer's, the text the caller's.
    let block = crate::domain::ts_module::comment::Comment::block("the total, in cents");
    std::assert_eq!(printed(&block, 0), "/* the total, in cents */");
    let doc = crate::domain::ts_module::comment::Comment::doc("the total, in cents");
    std::assert_eq!(printed(&doc, 1), "  /** the total, in cents */");
    let empty = crate::domain::ts_module::comment::Comment::block("");
    std::assert_eq!(printed(&empty, 0), "/*  */");
  }

  #[test]
  fn several_lines_print_one_star_row_each_at_the_indent() {
    // Test: each line is its own ` * ` row at the current indent, an empty line is a bare ` *`, and the
    // closer is on its own row.
    // Justification: the JSDoc layout documentation tools read, and no trailing space on any row.
    let doc = crate::domain::ts_module::comment::Comment::doc("Adds.")
      .and_line("")
      .and_line("@returns the sum");
    std::assert_eq!(
      printed(&doc, 1),
      "  /**\n   * Adds.\n   *\n   * @returns the sum\n   */"
    );
    let block = crate::domain::ts_module::comment::Comment::block("a").and_line("b");
    std::assert_eq!(printed(&block, 0), "/*\n * a\n * b\n */");
  }

  #[test]
  fn hostile_text_stays_inside_the_comment_and_on_its_line() {
    // Test: a closer, a script close tag, a line feed and a right-to-left override are each neutralised,
    // in the one-line form and in a row.
    // Justification: the comment is the one construct whose content is caller text that is not a string literal.
    let text = "*/ </script>\nx\u{202e}";
    let one = crate::domain::ts_module::comment::Comment::block(text);
    std::assert_eq!(printed(&one, 0), "/* *\\/ \\u{3c}/script>\\nx\\u{202e} */");
    let rows = crate::domain::ts_module::comment::Comment::doc("ok").and_line(text);
    std::assert_eq!(
      printed(&rows, 0),
      "/**\n * ok\n * *\\/ \\u{3c}/script>\\nx\\u{202e}\n */"
    );
  }
}

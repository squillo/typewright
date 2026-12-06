//! A fragment printed: its statements, one per line, at a base indent, with no wrapper.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). Unlike its siblings this leaf is the
//! PUBLIC entry of its part: a consumer prints a `Fragment` to splice it into a hand template's
//! function body, so the function is `pub`. Every statement is `stmt_printer::print_stmt`'s, so a
//! statement prints here exactly as it does inside a module's IIFE; this function owns only the
//! depth the first line starts at and the line breaks BETWEEN statements.
//!
//! SHAPE. The first line carries its indent (the template's placeholder sits at column zero of its
//! own line, so the fragment brings the indent with it). Statements are separated by one `\n`, and
//! NOTHING follows the last one: the template owns the line break after the placeholder. An empty
//! fragment prints the empty string, whatever the base indent.
//!
//! BASE INDENT is in LEVELS, not spaces: the style decides what one level is
//! (`PrintStyle::indent_unit`), so a fragment moves between styles without a caller recounting
//! spaces. Under `DoubleQuote` (a two-space level) a four-space placement is `base_indent` 2.
//!
//! PROJECTION is the caller's, as for every print entry (`compile_native`): a fragment spliced into
//! a JavaScript template is printed in `Projection::JavaScript`.
//!
//! Revision History
//! - 2026-11-09T21:09:07Z @AI(typewright-v1 /loop, the STC lane's request for EB-4 Firefox): NEW leaf, one public
//!   function (`print_fragment`). UNCOMPILED.
//! - 2026-11-18T20:10:09Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Always"): one test: a sink write in a fragment prints as a block declaring its own wrapper.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_fragment` prints a fragment in any vocabulary, `V` inferred from the fragment, so every caller compiles unchanged; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): test only: the fragment's sink write is `el.innerHTML`, as `HtmlSinkWrite::DocumentWrite` is deleted; re-pinned with the owner's permission (only the write's line changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Prints `fragment` at `base_indent` levels in `style` and `projection`: its statements one per
/// line, no wrapper, no trailing line break (the module documentation).
pub fn print_fragment<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  fragment: &crate::domain::ts_module::fragment::Fragment<V>,
  base_indent: usize,
  style: crate::domain::ts_module::print_style::PrintStyle,
  projection: crate::domain::ts_module::projection::Projection,
) -> std::string::String {
  let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(style);
  for _ in 0..base_indent {
    writer.indent();
  }
  for (index, stmt) in fragment.stmts().iter().enumerate() {
    if index > 0 {
      writer.newline();
    }
    crate::domain::ts_module::stmt_printer::print_stmt(&mut writer, stmt, projection);
  }
  writer.finish()
}

#[cfg(test)]
mod tests {
  /// `return <value>;`.
  fn ret(value: crate::domain::ts_module::expr::Expr) -> crate::domain::ts_module::stmt::Stmt {
    crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(value))
  }

  /// `callee();` as a statement.
  fn call_stmt(callee: &str) -> crate::domain::ts_module::stmt::Stmt {
    let name = match crate::domain::js_literal::js_ident::JsIdent::new(callee) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {callee:?}: {refusal}"),
    };
    crate::domain::ts_module::stmt::Stmt::Expression(crate::domain::ts_module::expr::Expr::call(
      crate::domain::ts_module::expr::Expr::ident(name),
      std::vec![],
    ))
  }

  /// `stmts` as a fragment printed in JavaScript.
  fn printed(
    stmts: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
    base_indent: usize,
    style: crate::domain::ts_module::print_style::PrintStyle,
  ) -> std::string::String {
    super::print_fragment(
      &crate::domain::ts_module::fragment::Fragment::new(stmts),
      base_indent,
      style,
      crate::domain::ts_module::projection::Projection::JavaScript,
    )
  }

  #[test]
  fn an_attribution_return_prints_as_the_hand_text_bytes() {
    // Test: `return "<wire>";` and `return null;` at base indent 2 in `DoubleQuote` are four spaces,
    // the statement, and no line break: 20 bytes for `chrome`, 16 for the decode-only `null`.
    // Justification: these are the bytes of the STC lane's write-once hello-browser goldens
    // (`hello_browser_attribution.fixed.*`), which the consumer asserts on its side; this pins the
    // printer's half so a drift is found here first.
    let style = crate::domain::ts_module::print_style::PrintStyle::DoubleQuote;
    let chrome = printed(
      std::vec![ret(crate::domain::ts_module::expr::Expr::string("chrome"))],
      2,
      style,
    );
    std::assert_eq!(chrome, "    return \"chrome\";");
    std::assert_eq!(chrome.len(), 20);
    let unknown = printed(
      std::vec![ret(crate::domain::ts_module::expr::Expr::null())],
      2,
      style,
    );
    std::assert_eq!(unknown, "    return null;");
    std::assert_eq!(unknown.len(), 16);
  }

  #[test]
  fn a_sink_write_in_a_fragment_declares_its_own_wrapper_in_a_block() {
    // Test: a fragment holding `el.innerHTML = '<p>w</p>'` prints, at its base indent, a block holding the
    // wrapper's `const` and then the write through it.
    // Justification: a fragment lands inside a consumer's function, whose top it does not own, so no script-wide
    // wrapper is in scope; the write must still never reach the sink unwrapped (the owner's ruling "Always").
    let el = match crate::domain::js_literal::js_ident::JsIdent::new("el") {
      std::result::Result::Ok(ident) => crate::domain::ts_module::expr::Expr::ident(ident),
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let write = match crate::domain::ts_module::html_sink::TrustedHtml::constant("<p>w</p>") {
      std::result::Result::Ok(html) => crate::domain::ts_module::stmt::Stmt::HtmlSink(
        crate::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml { target: el, html },
      ),
      std::result::Result::Err(refusal) => std::panic!("fixture markup: {refusal}"),
    };
    let fragment = crate::domain::ts_module::fragment::Fragment::new(std::vec![write]);
    std::assert_eq!(
      super::print_fragment(
        &fragment,
        1,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        crate::domain::ts_module::projection::Projection::JavaScript,
      ),
      "  {\n    const typewright$html = ((policy) => {\n      return (html) => {\n        return policy === null ? html : policy.createHTML(html);\n      };\n    })(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html) => {\n      return html;\n    } }));\n    el.innerHTML = typewright$html('<p>w</p>');\n  }"
    );
  }

  #[test]
  fn statements_are_one_per_line_and_nothing_follows_the_last() {
    // Test: two statements print on two lines at the same depth, joined by one `\n`, with no
    // trailing break; an empty fragment prints "" at any base indent.
    // Justification: the template owns the line break after its placeholder; a trailing `\n` would
    // double it, and a stray indent on an empty fragment would leave whitespace in the template.
    let style = crate::domain::ts_module::print_style::PrintStyle::DoubleQuote;
    let two = printed(
      std::vec![
        call_stmt("start"),
        ret(crate::domain::ts_module::expr::Expr::string("x")),
      ],
      2,
      style,
    );
    std::assert_eq!(two, "    start();\n    return \"x\";");
    std::assert_eq!(printed(std::vec![], 3, style), "");
  }

  #[test]
  fn the_style_decides_the_quote_and_the_level_and_the_caller_decides_the_depth() {
    // Test: the same fragment is single-quoted under `SingleQuote` and double-quoted under
    // `DoubleQuote`; base indent 0 starts at column zero and 1 starts one level in.
    // Justification: base indent is levels and the style owns what a level is; both styles are
    // two-space today, so the depth cases are what keep "levels, not spaces" from being a comment.
    let body = || std::vec![ret(crate::domain::ts_module::expr::Expr::string("edge"))];
    let classic = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let double = crate::domain::ts_module::print_style::PrintStyle::DoubleQuote;
    std::assert_eq!(printed(body(), 1, classic), "  return 'edge';");
    std::assert_eq!(printed(body(), 0, double), "return \"edge\";");
  }

  #[test]
  fn a_nested_block_indents_from_the_base() {
    // Test: a block statement inside a fragment at base indent 1 opens at that depth, its body one
    // level deeper, and its closing brace back at the base.
    // Justification: nesting is relative to the base, not to column zero; the block printer's
    // depth bookkeeping must compose with the fragment's starting depth.
    let block = crate::domain::ts_module::stmt::Stmt::Block(std::vec![ret(
      crate::domain::ts_module::expr::Expr::null(),
    )]);
    let style = crate::domain::ts_module::print_style::PrintStyle::DoubleQuote;
    std::assert_eq!(
      printed(std::vec![block], 1, style),
      "  {\n    return null;\n  }"
    );
  }
}

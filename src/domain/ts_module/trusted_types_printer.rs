//! `print_with_trusted_types`: a whole script printed, with the Trusted Types prelude when it writes a sink.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). A script that holds an HTML sink write begins with
//! the ambient declaration of `trustedTypes` (TypeScript only, `trusted_types_declaration_printer`) and the
//! wrapper (`trusted_types_prelude`), and each sink write calls the wrapper by name; a script with none prints
//! neither (the owner's rulings "Always" and "Per-script, closure-held", 2026-11-18).
//!
//! WHETHER a script writes a sink is the printer's own answer, not a second walk over the model that could
//! disagree with it: the script is printed once, and the writer counts the sink writes it printed
//! (`ScriptWriter::note_sink`). None: that text is the script, byte for byte what it was before Trusted Types. Some: the script is printed again, this time with the declaration and the prelude
//! where `print` places them. `served` counts the sink writes printed OUTSIDE the script that its wrapper
//! serves: a Svelte component's markup expressions, which read the instance script's names (the owner's ruling "One
//! wrapper per component", 2026-11-18); a script whose markup writes a sink carries the wrapper even when it
//! writes none itself. A sink printed where no wrapper is declared (a fragment) still never fails open: it
//! declares its own wrapper in a block around the write (`stmt_printer`).
//!
//! Revision History
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always" and "Per-script,
//!   closure-held"): NEW.
//! - 2026-11-18T19:50:44Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "One wrapper per component"): `served`, the sink writes printed outside the script that its wrapper serves.
//! - 2026-11-18T20:10:09Z @AI(typewright-v1 TW-11, Trusted Types): two tests: a script with no sink is printed once and unchanged; one that writes or serves a sink is printed again with the prelude.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): test only: the fixture sink write is `el.innerHTML`, as `HtmlSinkWrite::DocumentWrite` is deleted; one expected text re-pinned with the owner's permission.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The script `print` writes, in `style`. `print` is called with `false`, and once more with `true` when the
/// script printed a sink write or `served` is not zero; with `true` it must print the declaration and the
/// prelude at the script's top.
pub(crate) fn print_with_trusted_types(
  style: crate::domain::ts_module::print_style::PrintStyle,
  served: usize,
  print: impl Fn(&mut crate::domain::ts_module::script_writer::ScriptWriter, bool),
) -> std::string::String {
  // The probe's text is the answer only when it printed no sink write, so whether it took the wrapper as
  // declared cannot change what is returned.
  let mut probe = crate::domain::ts_module::script_writer::ScriptWriter::new(style);
  print(&mut probe, false);
  if probe.sinks_printed() + served == 0 {
    return probe.finish();
  }
  let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(style);
  writer.declare_wrapper();
  print(&mut writer, true);
  writer.finish()
}

#[cfg(test)]
mod tests {
  /// `el.innerHTML = '<p>'` as a typed sink write.
  fn sink() -> crate::domain::ts_module::stmt::Stmt {
    let el = match crate::domain::js_literal::js_ident::JsIdent::new("el") {
      std::result::Result::Ok(ident) => crate::domain::ts_module::expr::Expr::ident(ident),
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    match crate::domain::ts_module::html_sink::TrustedHtml::constant("<p>") {
      std::result::Result::Ok(html) => crate::domain::ts_module::stmt::Stmt::HtmlSink(
        crate::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml { target: el, html },
      ),
      std::result::Result::Err(refusal) => std::panic!("fixture markup: {refusal}"),
    }
  }

  /// `null;`, a statement that writes no sink.
  fn plain() -> crate::domain::ts_module::stmt::Stmt {
    crate::domain::ts_module::stmt::Stmt::Expression(crate::domain::ts_module::expr::Expr::null())
  }

  /// The script of `stmts` with `served`, and the `with_prelude` of every call of `print`, in order.
  fn run(
    stmts: &[crate::domain::ts_module::stmt::Stmt],
    served: usize,
  ) -> (std::string::String, std::vec::Vec<bool>) {
    let calls = std::cell::RefCell::new(std::vec::Vec::new());
    let text = super::print_with_trusted_types(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      served,
      |writer, with_prelude| {
        calls.borrow_mut().push(with_prelude);
        if with_prelude {
          writer.token(crate::domain::ts_module::token::Token::Var);
          writer.newline();
        }
        for stmt in stmts {
          crate::domain::ts_module::stmt_printer::print_stmt(
            writer,
            stmt,
            crate::domain::ts_module::projection::Projection::JavaScript,
          );
          writer.newline();
        }
      },
    );
    (text, calls.into_inner())
  }

  #[test]
  fn a_script_with_no_sink_is_printed_once_and_unchanged() {
    // Test: a script with no sink write and nothing served is printed once, without the prelude.
    // Justification: the owner's ruling "Always" adds the wrapper only where a sink is written: every other script's
    // bytes must stay what they were.
    std::assert_eq!(
      run(&[plain()], 0),
      (std::string::String::from("null;\n"), std::vec![false])
    );
  }

  #[test]
  fn a_script_that_writes_a_sink_or_serves_one_is_printed_again_with_the_prelude() {
    // Test: a script that writes a sink is printed twice, the second time with the prelude (marked here by `var`),
    // and the sink calls the wrapper by name; a script that writes none but serves one (`served` 1) is too.
    // Justification: the probe's count is the printer's own answer to "does this script write a sink", and a
    // component's markup is served by its script's wrapper (the owner's ruling "One wrapper per component").
    std::assert_eq!(
      run(&[plain(), sink()], 0),
      (
        std::string::String::from("var\nnull;\nel.innerHTML = typewright$html('<p>');\n"),
        std::vec![false, true]
      )
    );
    std::assert_eq!(
      run(&[plain()], 1),
      (
        std::string::String::from("var\nnull;\n"),
        std::vec![false, true]
      )
    );
  }
}

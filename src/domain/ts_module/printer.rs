//! THE ONE PRINTER: a `TsModule` in, the script text of one projection out.
//!
//! One printer over a typed writer (`script_writer::ScriptWriter`), two projections (TypeScript,
//! JavaScript); deterministic, total and injective over the declaration set (the design book ch15 §151,
//! §120; plan D11). Its parts, one item per file: this file (`print_module`, the house IIFE),
//! `block_printer` (blocks), `stmt_printer` (statements), `binding_printer` (declared names),
//! `expr_printer` (expressions), `type_printer` (types), `annotation_printer` (the erasable
//! `: Type` slot); the fixed spellings come from `token`, the vocabulary (`dom_interface` for `Page`) and
//! `print_style`. It prints a module in any vocabulary (`vocabulary`), reading a host position only through
//! the vocabulary's own functions, so a vocabulary defined outside the core prints here too. All of
//! them write through the one writer, which owns plan D5's token-boundary rule (CORRECTED
//! 2026-10-15: it separates `<` from a following `!`, and `--` from a following `>`), so the rule
//! holds for every byte any of them writes.
//!
//! Layout (`PrintStyle::SingleQuote`): one statement per line at the block's indent; a block is `{`,
//! its statements one level deeper, then `}` at the opening line's indent, or `{}` when empty;
//! `else` follows the closing brace on the same line; every statement except a block and an `if`
//! ends with `;` (no reliance on ASI), and a `return`'s value starts on the `return` line (a line
//! break after `return` is an automatic semicolon). An expression statement whose expression is a
//! bare string literal is parenthesized, so it is never a directive. A house-IIFE module is wrapped
//! in `(function () {` … `})();`; an ES module (`TsModule::module`) prints its items one per line
//! with no wrapper (`module_item_printer`); either way the output ends with one newline.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `print_module` (the house IIFE), `print_block`, `print_binding`, and the statements
//!   (`const`, `let`, expression, `if`/`else`, `return`, block).
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): one item per file:
//!   `print_block`, `print_binding` and the statements (with their tests) moved to `block_printer`,
//!   `binding_printer` and `stmt_printer`; this file keeps `print_module`. The layout paragraph is
//!   corrected: an `if` ends with `}` like a block, and a `return`'s value starts on the `return` line
//!   (the old text said it sat on its own line, the ASI hazard the code avoids).
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): `print_module` dispatches on the module's form: the
//!   house IIFE (now `iife_printer::print_iife`, bytes unchanged) or the ES module's items
//!   (`module_item_printer::print_items`). The layout paragraph names both.
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always" and "Per-script, closure-held"): `print_module` prints through `trusted_types_printer`: a script holding a sink write begins with the ambient declaration (TypeScript) and, first in its IIFE, the wrapper; a script with none is unchanged.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_module` prints a module in any vocabulary; the wrapper leads the IIFE's body (`print_iife`'s `lead`) instead of being copied into a Page body; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T21:06:10Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Prints `module` in `projection`: for the house IIFE form the IIFE around its body, then one
/// newline; for the ES module form its items, one per line.
pub(crate) fn print_module<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  module: &crate::domain::ts_module::module::TsModule<V>,
  projection: crate::domain::ts_module::projection::Projection,
) -> std::string::String {
  crate::domain::ts_module::trusted_types_printer::print_with_trusted_types(
    module.style(),
    0,
    |writer, with_prelude| match module.items() {
      std::option::Option::Some(items) => {
        crate::domain::ts_module::module_item_printer::print_items(
          writer,
          items,
          projection,
          with_prelude,
          module.foreign_globals(),
        )
      }
      std::option::Option::None => {
        crate::domain::ts_module::trusted_types_declaration_printer::print_declarations(
          writer,
          projection,
          false,
          module.foreign_globals(),
          with_prelude,
        );
        if with_prelude {
          let prelude = crate::domain::ts_module::trusted_types_prelude::trusted_types_prelude();
          crate::domain::ts_module::iife_printer::print_iife(
            writer,
            std::option::Option::Some(&prelude),
            module.body(),
            projection,
          );
        } else {
          crate::domain::ts_module::iife_printer::print_iife(
            writer,
            std::option::Option::None,
            module.body(),
            projection,
          );
        }
        writer.newline();
      }
    },
  )
}

#[cfg(test)]
mod tests {
  /// `callee()` as a statement.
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

  #[test]
  fn a_module_is_the_house_iife_ending_in_one_newline() {
    // Test: an empty module prints `(function () {})();` and a one-statement module indents its
    // body once, for both kinds and both projections.
    // Justification: the wrapper is the printer's, the same for every kind and projection.
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    for kind in [
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::artifact::script_kind::ScriptKind::Module,
    ] {
      for projection in [
        crate::domain::ts_module::projection::Projection::TypeScript,
        crate::domain::ts_module::projection::Projection::JavaScript,
      ] {
        let empty = crate::domain::ts_module::module::TsModule::iife(kind, style, std::vec![]);
        std::assert_eq!(
          super::print_module(&empty, projection),
          "(function () {})();\n"
        );
        let one = crate::domain::ts_module::module::TsModule::iife(
          kind,
          style,
          std::vec![call_stmt("start")],
        );
        std::assert_eq!(
          super::print_module(&one, projection),
          "(function () {\n  start();\n})();\n"
        );
      }
    }
  }
}

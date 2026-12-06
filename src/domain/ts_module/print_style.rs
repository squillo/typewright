//! `PrintStyle`: the closed set of print styles the one printer knows (first member `SingleQuote`).
//!
//! A style decides only formatting the model leaves open: the quote every string literal is printed
//! in and what one indent level is. It never decides a node: `const` and `let` (and M1A's `var`) are
//! model nodes the caller chooses, and the module wrapper is the module's. The printer matches this
//! enum; a new style is a LAST-POSITION variant (the design book ch15 §172). The typed layout hints
//! (`layout`, M1A) are still to come; today a non-empty block is always expanded one statement per
//! line and an empty block prints `{}`.
//!
//! PLAN DEVIATION, flagged for the plan owner on the W1b card: plan M1A defines
//! `PrintStyle::HouseClassic` (named `SingleQuote` since 2026-11-20) as "`var`, single quotes, 2-space indent", and plan W1B-MODEL pairs
//! `let`/`const` with a later `PrintStyle::Modern`. Here the style is formatting-only and the
//! declaration keyword is the model's (`Stmt::Const`, `Stmt::Let`; M1A's `var` is a later
//! variant), so `SingleQuote` prints whichever keyword the caller built. The first generated seam
//! uses `const` under `SingleQuote`. Until the plan's M1A line is amended, read this paragraph as
//! the code's actual contract.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `PrintStyle::HouseClassic` (single-quoted literals, a two-space indent), `quote_style`,
//!   `indent_unit`.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial + W1B-MODEL (`let`/`const` and arrows,
//!   landed ahead of their section), review fix): docs only: the deviation from M1A's
//!   "HouseClassic (`var`…)" line is recorded above; code unchanged.
//! - 2026-11-08T20:50:58Z @AI(typewright-v1 W6 landing lane E): `HouseDouble` appended LAST (double-quoted string literals, a two-space indent); `quote_style` and
//!   `indent_unit` gain its arm; `HouseClassic` is unchanged, byte for byte.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote`, and the tests named for them are renamed to match (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A print style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrintStyle {
  /// The single-quote style: single-quoted string literals and a two-space indent (the
  /// spelling the hand-written realizer seams use, so a seam can move onto the generator with zero
  /// byte movement in its literals and indentation).
  SingleQuote,
  /// The double-quote style: double-quoted string literals and a two-space indent (the spelling of a
  /// consumer whose hand-written scripts quote with `"`, so it can move onto the generator with zero byte
  /// movement in its literals). Only the quote differs from `SingleQuote`.
  DoubleQuote,
}

impl PrintStyle {
  /// The quote every string literal is printed in.
  pub const fn quote_style(self) -> crate::domain::js_literal::quote_style::QuoteStyle {
    match self {
      PrintStyle::SingleQuote => crate::domain::js_literal::quote_style::QuoteStyle::Single,
      PrintStyle::DoubleQuote => crate::domain::js_literal::quote_style::QuoteStyle::Double,
    }
  }

  /// The text of one indent level.
  pub const fn indent_unit(self) -> &'static str {
    match self {
      PrintStyle::SingleQuote => "  ",
      PrintStyle::DoubleQuote => "  ",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn single_quote_is_single_quotes_and_two_spaces() {
    // Test: the style's two choices.
    // Justification: every byte pin the printer's tests hold reads these two values.
    let style = super::PrintStyle::SingleQuote;
    std::assert_eq!(
      super::PrintStyle::quote_style(style),
      crate::domain::js_literal::quote_style::QuoteStyle::Single
    );
    std::assert_eq!(super::PrintStyle::indent_unit(style).as_bytes(), b"  ");
  }

  #[test]
  fn double_quote_is_double_quotes_and_two_spaces() {
    // Test: `DoubleQuote`'s two choices, and that it is a different style from `SingleQuote` only in the quote.
    // Justification: a consumer of the double-quote style reads these two values through the writer, so a
    // style that drifted to single quotes or a tab would move every byte of its scripts.
    let style = super::PrintStyle::DoubleQuote;
    std::assert_eq!(
      super::PrintStyle::quote_style(style),
      crate::domain::js_literal::quote_style::QuoteStyle::Double
    );
    std::assert_eq!(super::PrintStyle::indent_unit(style).as_bytes(), b"  ");
    std::assert_ne!(style, super::PrintStyle::SingleQuote);
    std::assert_eq!(
      super::PrintStyle::indent_unit(style),
      super::PrintStyle::indent_unit(super::PrintStyle::SingleQuote)
    );
  }

  #[test]
  fn a_module_under_double_quote_quotes_with_double_and_indents_two_spaces() {
    // Test: the one-statement house IIFE `show('x')` prints `show("x");` two spaces in under `DoubleQuote`, in both
    // projections, and prints `show('x');` under `SingleQuote`.
    // Justification: the style reaches the bytes only through the writer's quote and indent unit; this pins both
    // ends at the module level, byte for byte, so the new style cannot change the old one.
    let name = match crate::domain::js_literal::js_ident::JsIdent::new("show") {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let body = || {
      std::vec![crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::call(
          crate::domain::ts_module::expr::Expr::ident(name.clone()),
          std::vec![crate::domain::ts_module::expr::Expr::string("x")],
        ),
      )]
    };
    let kind = crate::domain::artifact::script_kind::ScriptKind::Classic;
    let double = crate::domain::ts_module::module::TsModule::iife(
      kind,
      super::PrintStyle::DoubleQuote,
      body(),
    );
    let classic = crate::domain::ts_module::module::TsModule::iife(
      kind,
      super::PrintStyle::SingleQuote,
      body(),
    );
    for projection in [
      crate::domain::ts_module::projection::Projection::TypeScript,
      crate::domain::ts_module::projection::Projection::JavaScript,
    ] {
      std::assert_eq!(
        crate::domain::ts_module::printer::print_module(&double, projection),
        "(function () {\n  show(\"x\");\n})();\n"
      );
      std::assert_eq!(
        crate::domain::ts_module::printer::print_module(&classic, projection),
        "(function () {\n  show('x');\n})();\n"
      );
    }
  }
}

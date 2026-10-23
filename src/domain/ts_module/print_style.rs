//! `PrintStyle`: the closed set of house print styles the one printer knows (first member `HouseClassic`).
//!
//! A style decides only formatting the model leaves open: the quote every string literal is printed
//! in and what one indent level is. It never decides a node: `const` and `let` (and M1A's `var`) are
//! model nodes the caller chooses, and the module wrapper is the module's. The printer matches this
//! enum; a new style is a LAST-POSITION variant (SQUILLO_BOOK ch15 §172). The typed layout hints
//! (`layout`, M1A) are still to come; today a non-empty block is always expanded one statement per
//! line and an empty block prints `{}`.
//!
//! PLAN DEVIATION, flagged for the plan owner on the W1b card: plan M1A defines
//! `PrintStyle::HouseClassic` as "`var`, single quotes, 2-space indent", and plan W1B-MODEL pairs
//! `let`/`const` with a later `PrintStyle::Modern`. Here the style is formatting-only and the
//! declaration keyword is the model's (`Stmt::Const`, `Stmt::Let`; M1A's `var` is a later
//! variant), so `HouseClassic` prints whichever keyword the caller built. The first generated seam
//! uses `const` under `HouseClassic`. Until the plan's M1A line is amended, read this paragraph as
//! the code's actual contract.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `PrintStyle::HouseClassic` (single-quoted literals, a two-space indent), `quote_style`,
//!   `indent_unit`.
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial + W1B-MODEL (`let`/`const` and arrows,
//!   landed ahead of their section), review fix): docs only: the deviation from M1A's
//!   "HouseClassic (`var`…)" line is recorded above; code unchanged.

/// A house print style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrintStyle {
  /// The house classic-script style: single-quoted string literals and a two-space indent (the
  /// spelling the hand-written realizer seams use, so a seam can move onto the generator with zero
  /// byte movement in its literals and indentation).
  HouseClassic,
}

impl PrintStyle {
  /// The quote every string literal is printed in.
  pub const fn quote_style(self) -> crate::domain::js_literal::quote_style::QuoteStyle {
    match self {
      PrintStyle::HouseClassic => crate::domain::js_literal::quote_style::QuoteStyle::Single,
    }
  }

  /// The text of one indent level.
  pub const fn indent_unit(self) -> &'static str {
    match self {
      PrintStyle::HouseClassic => "  ",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn house_classic_is_single_quotes_and_two_spaces() {
    // Test: the style's two choices.
    // Justification: every byte pin the printer's tests hold reads these two values.
    let style = super::PrintStyle::HouseClassic;
    std::assert_eq!(
      super::PrintStyle::quote_style(style),
      crate::domain::js_literal::quote_style::QuoteStyle::Single
    );
    std::assert_eq!(super::PrintStyle::indent_unit(style).as_bytes(), b"  ");
  }
}

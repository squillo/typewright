//! `Fragment`: a statement sequence printed at a placeholder inside a function a hand template already owns.
//!
//! A fragment is the typed form of a few statements that sit INSIDE someone else's function body (a
//! worker's `return "chrome";` in `attributedBrowser()`), at a base indent and with no wrapper: no IIFE,
//! no braces, no line break after the last statement (the template owns the line it lands on). It is the
//! transliterate-first step (plan D6, the design book ch15 §527): a Rust `format!` arm that spells
//! JavaScript moves onto the typed statements the one printer already prints, with the bytes unchanged.
//!
//! The base indent is NOT part of the value. Where a fragment lands is the placement's fact, so the same
//! fragment prints at any depth and in either print style (`fragment_printer::print_fragment`). The plan's
//! M1B sketch also named `context_params` (parameters the surrounding function supplies); the request that
//! minted this type needs none, so none is minted (the design book ch15 §128, no speculative surface). The
//! field is private, so a later one is a LAST-POSITION addition that moves no caller.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-11-09T21:08:36Z @AI(typewright-v1 /loop, the STC lane's request for EB-4 Firefox): FILLED. `Fragment` (an ordered
//!   `Vec<Stmt>`), `new`, `stmts`. `base_indent` is a print argument, not a field (the placeholder text
//!   listed it as a field; a value reused at two depths would otherwise need two copies). UNCOMPILED.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Fragment` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `stmts` is at every vocabulary, for the generic `print_fragment`; `new` stays Page's.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): the doc names the print style by its new name (`PrintStyle::SingleQuote`, `PrintStyle::DoubleQuote`); docs only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A statement sequence, printed at a placeholder inside a hand function (the module documentation).
#[derive(Debug, Clone, PartialEq)]
pub struct Fragment<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The statements, in source order.
  stmts: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
}

impl Fragment {
  /// A fragment of `stmts`, in order.
  pub fn new(stmts: std::vec::Vec<crate::domain::ts_module::stmt::Stmt>) -> Fragment {
    Fragment { stmts }
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> Fragment<V> {
  /// The statements, in source order.
  pub fn stmts(&self) -> &[crate::domain::ts_module::stmt::Stmt<V>] {
    &self.stmts
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_fragment_keeps_its_statements_in_order() {
    // Test: the statements a fragment is built from come back in the order given, and an empty
    // fragment has none.
    // Justification: print order is source order; a reordering here would reorder a template's body.
    let first = crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None);
    let second = crate::domain::ts_module::stmt::Stmt::Block(std::vec![]);
    let fragment = super::Fragment::new(std::vec![first.clone(), second.clone()]);
    std::assert_eq!(fragment.stmts(), &[first, second]);
    std::assert!(super::Fragment::new(std::vec![]).stmts().is_empty());
  }
}

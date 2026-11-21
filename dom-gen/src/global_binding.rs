//! `GlobalBinding`: whether a global value is declared with `var` or `const`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// How a global value is bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GlobalBinding {
  /// `declare var`.
  Var,
  /// `declare const` (lib.dom.d.ts has one: `declare const name: void;`).
  Const,
}

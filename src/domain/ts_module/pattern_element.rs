//! `PatternElement`: one element an array pattern reads (`pattern::Pattern::Array`), `value = default`.
//!
//! A hole is not an element: it is a `None` in the pattern's list.
//!
//! Revision History
//! - 2026-11-18T13:30:00Z @AI(PRD-875-EXT TW-11 L8, destructuring): NEW.

/// One element of an array pattern.
#[derive(Debug, Clone, PartialEq)]
pub struct PatternElement {
  /// What the value read binds.
  pub value: crate::domain::ts_module::pattern::Pattern,
  /// The value bound when the value read is `undefined`; `None` prints no default.
  pub default: std::option::Option<crate::domain::ts_module::expr::Expr>,
}

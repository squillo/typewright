//! `PatternElement`: one element an array pattern reads (`pattern::Pattern::Array`), `value = default`.
//!
//! A hole is not an element: it is a `None` in the pattern's list.
//!
//! Revision History
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `PatternElement` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One element of an array pattern.
#[derive(Debug, Clone, PartialEq)]
pub struct PatternElement<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// What the value read binds.
  pub value: crate::domain::ts_module::pattern::Pattern<V>,
  /// The value bound when the value read is `undefined`; `None` prints no default.
  pub default: std::option::Option<crate::domain::ts_module::expr::Expr<V>>,
}

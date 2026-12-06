//! `MarkupExpression`: one `{...}` the oracle's Svelte splitter (`split_markup`) found in a component's markup.
//!
//! Revision History
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): NEW.
//! - 2026-11-20T03:16:00Z @AI(typewright-v1, Svelte component tags for a consumer's Layout-by-route): `component`, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One `{...}` of a component's markup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkupExpression {
  /// The text between the braces, as printed.
  pub text: std::string::String,
  /// Whether the byte before its `{` is `=`: the one place the printer writes an attribute whose value is an
  /// expression (`name={...}`). An expression anywhere else in an attribute is outside the reader's subset.
  pub follows_equals: bool,
  /// Whether this is a component tag, `<Name />`, rather than a `{...}`; `text` is then the name. Appended last.
  pub component: bool,
}

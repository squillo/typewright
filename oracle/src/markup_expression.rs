//! `MarkupExpression`: one `{...}` the oracle's Svelte splitter (`split_markup`) found in a component's markup.
//!
//! Revision History
//! - 2026-11-18T14:03:00Z @AI(PRD-875-EXT TW-11 L12, the Svelte oracle): NEW.
//! - 2026-11-20T03:16:00Z @AI(PRD-875-EXT, Svelte component tags for Nimble's Layout-by-route): `component`, appended last.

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

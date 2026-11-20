//! `SwitchCase`: one `case test: { body }` of a `switch`.
//!
//! The model's `switch` holds its cases in order and at most one `default`, which always prints last, so a
//! second `default` (a SyntaxError) cannot be built. Every case body prints as a block, `case 1: { … }`: the
//! body is its own scope, so two cases may each declare the same `const` name, which in a bare case list is a
//! redeclaration. A `break` inside the block still leaves the `switch`, and a case whose body is empty falls
//! through to the next one, as in the language.
//!
//! Revision History
//! - 2026-11-18T00:00:00Z @AI(PRD-875-EXT TW-11 L7): NEW.
//! - 2026-11-20T03:37:20Z @AI(PRD-875-EXT TW-10 E8, the vocabulary parameter, on Scott's ruling "Generic now, Page in core"): `SwitchCase` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.

/// One `case test: { body }` of a `switch`.
#[derive(Debug, Clone, PartialEq)]
pub struct SwitchCase<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The value compared with the discriminant by `===`.
  pub test: crate::domain::ts_module::expr::Expr<V>,
  /// The statements run from this case on, until a `break`.
  pub body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
}

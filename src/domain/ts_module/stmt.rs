//! `Stmt`: the statement nodes.
//!
//! LANGUAGE-NEUTRAL (Scott's F3): no TypeScript-only syntax lives here, so the TypeScript printer
//! and the Python printer (`domain::py_module`, W5-HERMES) print the same nodes; a declaration's type
//! is its `Binding`'s erasable annotation slot. Closed enum, matched exhaustively; bodies are ordered
//! `Vec`s (plan D11).
//!
//! Invalid programs are unrepresentable where the shape allows it: a `const` always has an
//! initializer (a `const` without one is an early SyntaxError) and a declaration names exactly one
//! `Binding`. A `return` is valid wherever the model can place it: every body is a function body
//! (an arrow's block, or the module's IIFE, see `module`). M1A's remaining statements (`var`,
//! function declarations, classic `for`, `try`/`catch`, `Stmt::Blank`) are LAST-POSITION variants.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `Stmt::{Const, Let, Expression, If, Return, Block}`.
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): `Binding` is read from its own
//!   leaf (`binding::Binding`); the nodes are unchanged.

/// A statement.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
  /// `const binding = init;`
  Const {
    /// The declared name and its annotation.
    binding: crate::domain::ts_module::binding::Binding,
    /// The initializer (a `const` always has one).
    init: crate::domain::ts_module::expr::Expr,
  },
  /// `let binding;` or `let binding = init;`
  Let {
    /// The declared name and its annotation.
    binding: crate::domain::ts_module::binding::Binding,
    /// The initializer, if any.
    init: std::option::Option<crate::domain::ts_module::expr::Expr>,
  },
  /// `expr;` (a bare string literal is printed in parentheses, so it is never a directive such as
  /// `'use strict'`).
  Expression(crate::domain::ts_module::expr::Expr),
  /// `if (test) { consequent }` with an optional `else { alternate }`.
  If {
    /// The condition.
    test: crate::domain::ts_module::expr::Expr,
    /// The statements run when the condition holds.
    consequent: std::vec::Vec<Stmt>,
    /// The statements run otherwise; `None` prints no `else`, `Some(empty)` prints `else {}`.
    alternate: std::option::Option<std::vec::Vec<Stmt>>,
  },
  /// `return;` or `return value;` (the value always starts on the `return` line).
  Return(std::option::Option<crate::domain::ts_module::expr::Expr>),
  /// `{ statements }`.
  Block(std::vec::Vec<Stmt>),
}

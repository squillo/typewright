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
//! - 2026-10-24T19:55:00Z @AI(PRD-875-EXT P1): `HtmlSink` added LAST-POSITION (§172): the typed way to write
//!   an HTML sink (plan D10).
//! - 2026-11-15T02:05:00Z @AI(PRD-875-EXT TW-11 S1, L11): `Stmt::Comment`, appended last: a block or JSDoc comment (`comment::Comment`).
//! - 2026-11-15T03:40:00Z @AI(PRD-875-EXT TW-11 S1, L1): `Stmt::Function`, appended last: a function declaration (`function_decl::FunctionDecl`).
//! - 2026-11-17T19:00:00Z @AI(PRD-875-EXT TW-11 L7): `Throw`, `Try`, `ForOf`, `While`, `Break` and `Continue`, appended last.
//! - 2026-11-18T00:00:00Z @AI(PRD-875-EXT TW-11 L7): `Switch`, appended last.
//! - 2026-11-18T02:30:00Z @AI(PRD-875-EXT TW-11 L8): `Class`, appended last.
//! - 2026-11-18T13:30:00Z @AI(PRD-875-EXT TW-11 L8, destructuring): `ConstPattern` and `LetPattern`, appended last.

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
  /// A write through an HTML-parsing DOM API (`innerHTML`, `outerHTML`, `insertAdjacentHTML`,
  /// `document.write`). It prints as the ordinary assignment or call, but the model keeps the fact that it
  /// is a sink write and that its markup is a `TrustedHtml`; this is the only way to write one.
  HtmlSink(crate::domain::ts_module::html_sink::HtmlSinkWrite),
  /// A block comment or a JSDoc comment on its own line or lines (`comment::Comment`); every line is
  /// printed through the one comment encoder. Appended last (TW-11 L11).
  Comment(crate::domain::ts_module::comment::Comment),
  /// A function declaration, `function name(params) { body }` (`function_decl::FunctionDecl`); hoisted,
  /// unlike an arrow bound with `const`. Appended last (TW-11 L1).
  Function(crate::domain::ts_module::function_decl::FunctionDecl),
  /// `throw value;`. Appended last (TW-11 L7), as the five below.
  Throw(crate::domain::ts_module::expr::Expr),
  /// `try { block }` followed by a `catch`, a `finally` or both (`try_rest::TryRest`).
  Try {
    /// The guarded statements.
    block: std::vec::Vec<Stmt>,
    /// The `catch`, the `finally`, or both.
    rest: crate::domain::ts_module::try_rest::TryRest,
  },
  /// `for (const item of iterable) { body }`. The binding is always `const` and carries no annotation: TypeScript
  /// allows none there.
  ForOf {
    /// The name bound to each value.
    item: crate::domain::js_literal::js_ident::JsIdent,
    /// The iterable.
    iterable: crate::domain::ts_module::expr::Expr,
    /// The loop body.
    body: std::vec::Vec<Stmt>,
  },
  /// `while (test) { body }`.
  While {
    /// The condition, tested before each pass.
    test: crate::domain::ts_module::expr::Expr,
    /// The loop body.
    body: std::vec::Vec<Stmt>,
  },
  /// `break;` (unlabelled). The model does not check that it stands inside a loop; outside one the printed
  /// text is a SyntaxError, which the oracle's parse reports.
  Break,
  /// `continue;` (unlabelled), with the same unchecked rule as `Break`.
  Continue,
  /// `switch (discriminant) { case test: { body } … default: { body } }` (`switch_case::SwitchCase`). Every
  /// case body prints as a block, and the one `default`, if any, prints after every case. Appended last
  /// (TW-11 L7).
  Switch {
    /// The value each case's test is compared with, by `===`.
    discriminant: crate::domain::ts_module::expr::Expr,
    /// The cases, in order.
    cases: std::vec::Vec<crate::domain::ts_module::switch_case::SwitchCase>,
    /// The statements of `default:`; `None` prints no `default`.
    default: std::option::Option<std::vec::Vec<Stmt>>,
  },
  /// `class Name[ extends Base] { … }` (`class_decl::ClassDecl`, checked when built). A declaration ends at its
  /// closing brace: it takes no semicolon. Appended last (TW-11 L8).
  Class(crate::domain::ts_module::class_decl::ClassDecl),
  /// `const { a, b: c } = init;` or `const [a, , b] = init;`: a destructuring declaration
  /// (`destructuring::Destructuring`, checked when built), with an optional annotation for the whole pattern
  /// (`const { a }: T = init;`), erased from the JavaScript as every annotation is. Appended last (TW-11 L8), as the
  /// one below.
  ConstPattern {
    /// The pattern bound.
    pattern: crate::domain::ts_module::destructuring::Destructuring,
    /// The type of the whole value, printed only in the TypeScript projection.
    annotation: std::option::Option<crate::domain::ts_module::types::TsType>,
    /// The value destructured.
    init: crate::domain::ts_module::expr::Expr,
  },
  /// `let { a } = init;`: as `ConstPattern`, bound by `let`. A destructuring `let` always has an initializer.
  LetPattern {
    /// The pattern bound.
    pattern: crate::domain::ts_module::destructuring::Destructuring,
    /// The type of the whole value, printed only in the TypeScript projection.
    annotation: std::option::Option<crate::domain::ts_module::types::TsType>,
    /// The value destructured.
    init: crate::domain::ts_module::expr::Expr,
  },
}

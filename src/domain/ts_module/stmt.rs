//! `Stmt`: the statement nodes.
//!
//! LANGUAGE-NEUTRAL (the owner's F3): no TypeScript-only syntax lives here, so the TypeScript printer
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
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `Stmt::{Const, Let, Expression, If, Return, Block}`.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): `Binding` is read from its own
//!   leaf (`binding::Binding`); the nodes are unchanged.
//! - 2026-10-24T19:55:00Z @AI(typewright-v1 P1): `HtmlSink` added LAST-POSITION (§172): the typed way to write
//!   an HTML sink (plan D10).
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): `Stmt::Comment`, appended last: a block or JSDoc comment (`comment::Comment`).
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): `Stmt::Function`, appended last: a function declaration (`function_decl::FunctionDecl`).
//! - 2026-11-17T19:00:00Z @AI(typewright-v1 TW-11 L7): `Throw`, `Try`, `ForOf`, `While`, `Break` and `Continue`, appended last.
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): `Switch`, appended last.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): `Class`, appended last.
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): `ConstPattern` and `LetPattern`, appended last.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Stmt` gains the vocabulary parameter `V` (default `Page`); `HtmlSink` holds `V::HtmlSink`, and every carried model type is at `V`.
//! - 2026-11-20T04:25:56Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `CrossingFunction { environment, function }`, appended last.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): doc only: `HtmlSink`'s list of APIs loses `document.write`, whose sink write is deleted.
//! - 2026-11-28T20:39:28Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): add a match whose selected arm always exits.
//! - 2026-11-28T22:33:37Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): store the checked lexical binding in the control statement.
//! - 2026-11-29T00:23:23Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): the variant `Switch` is deleted. `Match`, the replacement whose every arm exits, is the one statement that prints `switch`; nothing in typewright or the OS built `Switch`.
//! - 2026-12-03T21:20:06Z @AI(typewright-v1 G7, on the owner's ruling "Local, first in IIFE (Recommended)"): Carry local data declarations through both projections.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A statement.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// `const binding = init;`
  Const {
    /// The declared name and its annotation.
    binding: crate::domain::ts_module::binding::Binding<V>,
    /// The initializer (a `const` always has one).
    init: crate::domain::ts_module::expr::Expr<V>,
  },
  /// `let binding;` or `let binding = init;`
  Let {
    /// The declared name and its annotation.
    binding: crate::domain::ts_module::binding::Binding<V>,
    /// The initializer, if any.
    init: std::option::Option<crate::domain::ts_module::expr::Expr<V>>,
  },
  /// `expr;` (a bare string literal is printed in parentheses, so it is never a directive such as
  /// `'use strict'`).
  Expression(crate::domain::ts_module::expr::Expr<V>),
  /// `if (test) { consequent }` with an optional `else { alternate }`.
  If {
    /// The condition.
    test: crate::domain::ts_module::expr::Expr<V>,
    /// The statements run when the condition holds.
    consequent: std::vec::Vec<Stmt<V>>,
    /// The statements run otherwise; `None` prints no `else`, `Some(empty)` prints `else {}`.
    alternate: std::option::Option<std::vec::Vec<Stmt<V>>>,
  },
  /// `return;` or `return value;` (the value always starts on the `return` line).
  Return(std::option::Option<crate::domain::ts_module::expr::Expr<V>>),
  /// `{ statements }`.
  Block(std::vec::Vec<Stmt<V>>),
  /// A write through an HTML-parsing DOM API (`innerHTML`, `outerHTML`, `insertAdjacentHTML`). It prints
  /// as the ordinary assignment or call, but the model keeps the fact that it is a sink write and that its
  /// markup is a `TrustedHtml`; this is the only way to write one.
  HtmlSink(V::HtmlSink),
  /// A block comment or a JSDoc comment on its own line or lines (`comment::Comment`); every line is
  /// printed through the one comment encoder. Appended last (TW-11 L11).
  Comment(crate::domain::ts_module::comment::Comment),
  /// A function declaration, `function name(params) { body }` (`function_decl::FunctionDecl`); hoisted,
  /// unlike an arrow bound with `const`. Appended last (TW-11 L1).
  Function(crate::domain::ts_module::function_decl::FunctionDecl<V>),
  /// `throw value;`. Appended last (TW-11 L7), as the five below.
  Throw(crate::domain::ts_module::expr::Expr<V>),
  /// `try { block }` followed by a `catch`, a `finally` or both (`try_rest::TryRest`).
  Try {
    /// The guarded statements.
    block: std::vec::Vec<Stmt<V>>,
    /// The `catch`, the `finally`, or both.
    rest: crate::domain::ts_module::try_rest::TryRest<V>,
  },
  /// `for (const item of iterable) { body }`. The binding is always `const` and carries no annotation: TypeScript
  /// allows none there.
  ForOf {
    /// The name bound to each value.
    item: crate::domain::js_literal::name::Name,
    /// The iterable.
    iterable: crate::domain::ts_module::expr::Expr<V>,
    /// The loop body.
    body: std::vec::Vec<Stmt<V>>,
  },
  /// `while (test) { body }`.
  While {
    /// The condition, tested before each pass.
    test: crate::domain::ts_module::expr::Expr<V>,
    /// The loop body.
    body: std::vec::Vec<Stmt<V>>,
  },
  /// `break;` (unlabelled). The model does not check that it stands inside a loop; outside one the printed
  /// text is a SyntaxError, which the oracle's parse reports.
  Break,
  /// `continue;` (unlabelled), with the same unchecked rule as `Break`.
  Continue,
  /// `class Name[ extends Base] { … }` (`class_decl::ClassDecl`, checked when built). A declaration ends at its
  /// closing brace: it takes no semicolon. Appended last (TW-11 L8).
  Class(crate::domain::ts_module::class_decl::ClassDecl<V>),
  /// `const { a, b: c } = init;` or `const [a, , b] = init;`: a destructuring declaration
  /// (`destructuring::Destructuring`, checked when built), with an optional annotation for the whole pattern
  /// (`const { a }: T = init;`), erased from the JavaScript as every annotation is. Appended last (TW-11 L8), as the
  /// one below.
  ConstPattern {
    /// The pattern bound.
    pattern: crate::domain::ts_module::destructuring::Destructuring<V>,
    /// The type of the whole value, printed only in the TypeScript projection.
    annotation: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
    /// The value destructured.
    init: crate::domain::ts_module::expr::Expr<V>,
  },
  /// `let { a } = init;`: as `ConstPattern`, bound by `let`. A destructuring `let` always has an initializer.
  LetPattern {
    /// The pattern bound.
    pattern: crate::domain::ts_module::destructuring::Destructuring<V>,
    /// The type of the whole value, printed only in the TypeScript projection.
    annotation: std::option::Option<crate::domain::ts_module::types::TsType<V>>,
    /// The value destructured.
    init: crate::domain::ts_module::expr::Expr<V>,
  },
  /// `function name(…) { … }`, as `Function` prints it, marked as running in `environment` rather than in the
  /// program's own: a declared function a host call hands to another environment (`Expr::Crossing` is the same
  /// mark on an expression). It prints exactly as `Function(function)` does, so the marker changes no byte; its
  /// name is bound where it is declared, and the capability audit reads its body against `environment`'s profile,
  /// in a scope of its own. Appended last (TW-10 E2, the owner's ruling "Stmt marker too").
  CrossingFunction {
    /// Where the function runs.
    environment: crate::domain::environment::target_environment::Environment,
    /// The declaration.
    function: crate::domain::ts_module::function_decl::FunctionDecl<V>,
  },
  /// Runs the first matching arm, or the otherwise arm when present.
  Match {
    /// The value evaluated once before testing the arms.
    subject: crate::domain::ts_module::expr::Expr<V>,
    /// The scoped arms, each with its exit.
    arms: crate::domain::ts_module::match_arms::MatchArms<V>,
  },
  /// A local interface generated from a data declaration.
  LocalInterface(crate::domain::ts_module::interface_decl::InterfaceDecl<V>),
  /// A local type alias generated from a data declaration.
  LocalAlias(crate::domain::ts_module::type_alias_decl::TypeAliasDecl<V>),
}

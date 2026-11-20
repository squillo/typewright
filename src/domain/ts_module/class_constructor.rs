//! `ClassConstructor`: the constructor of a class, `constructor(params) { super(args); body }`.
//!
//! A class has at most one, so `ClassDecl` holds it as an `Option`. In a class that extends another, the
//! constructor must call `super(…)` before it reads `this`; here that call is part of the constructor, printed as
//! its first statement, so it cannot be forgotten or misplaced. `ClassDecl::new` refuses a derived class's
//! constructor without it, and a base class's constructor with it (a SyntaxError).
//!
//! Revision History
//! - 2026-11-18T02:30:00Z @AI(PRD-875-EXT TW-11 L8): NEW.
//! - 2026-11-20T03:37:20Z @AI(PRD-875-EXT TW-10 E8, the vocabulary parameter, on Scott's ruling "Generic now, Page in core"): `ClassConstructor` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.

/// The constructor of a class (`class_decl::ClassDecl`).
#[derive(Debug, Clone, PartialEq)]
pub struct ClassConstructor<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The parameters.
  pub params: std::vec::Vec<crate::domain::ts_module::binding::Binding<V>>,
  /// The arguments of the `super(…)` call that opens the body, in a class that extends another; `None` in a
  /// base class.
  pub super_args: std::option::Option<std::vec::Vec<crate::domain::ts_module::expr::Expr<V>>>,
  /// The statements after the `super(…)` call.
  pub body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
}

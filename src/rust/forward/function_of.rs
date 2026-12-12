//! `function_of`: an arrow's parameters, return annotation and body as the function declaration `define` prints.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

/// `function name(params): returns { body }` of `arrow`, `async` when the arrow is; an expression body is
/// `return value;`. `None` for anything but one of the four arrows.
pub(super) fn function_of(
  name: crate::domain::js_literal::js_ident::JsIdent,
  arrow: &crate::domain::ts_module::expr::Expr,
) -> std::option::Option<crate::domain::ts_module::function_decl::FunctionDecl> {
  match arrow {
    crate::domain::ts_module::expr::Expr::Arrow {
      params,
      returns,
      body,
    } => std::option::Option::Some(crate::domain::ts_module::function_decl::FunctionDecl::new(
      name,
      params.clone(),
      returns.clone(),
      body.clone(),
    )),
    crate::domain::ts_module::expr::Expr::AsyncArrow {
      params,
      returns,
      body,
    } => std::option::Option::Some(
      crate::domain::ts_module::function_decl::FunctionDecl::new(
        name,
        params.clone(),
        returns.clone(),
        body.clone(),
      )
      .asynchronous(),
    ),
    crate::domain::ts_module::expr::Expr::ValueArrow {
      params,
      returns,
      value,
    } => std::option::Option::Some(crate::domain::ts_module::function_decl::FunctionDecl::new(
      name,
      params.clone(),
      returns.clone(),
      std::vec![crate::domain::ts_module::stmt::Stmt::Return(
        std::option::Option::Some(value.as_ref().clone()),
      )],
    )),
    crate::domain::ts_module::expr::Expr::AsyncValueArrow {
      params,
      returns,
      value,
    } => std::option::Option::Some(
      crate::domain::ts_module::function_decl::FunctionDecl::new(
        name,
        params.clone(),
        returns.clone(),
        std::vec![crate::domain::ts_module::stmt::Stmt::Return(
          std::option::Option::Some(value.as_ref().clone()),
        )],
      )
      .asynchronous(),
    ),
    _ => std::option::Option::None,
  }
}

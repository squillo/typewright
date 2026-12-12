//! `runs_no_code`: whether evaluating a top-level statement can run no code of the script's.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

/// Whether `stmt` is a `const` that holds an arrow, of any of the four kinds, or a function declaration: evaluating
/// either makes a function and calls nothing. Every other statement may call one, so `Block::define` refuses it
/// between a forward function's `forward` and its body.
pub(super) fn runs_no_code(stmt: &crate::domain::ts_module::stmt::Stmt) -> bool {
  match stmt {
    crate::domain::ts_module::stmt::Stmt::Const { init, .. } => std::matches!(
      init,
      crate::domain::ts_module::expr::Expr::Arrow { .. }
        | crate::domain::ts_module::expr::Expr::AsyncArrow { .. }
        | crate::domain::ts_module::expr::Expr::ValueArrow { .. }
        | crate::domain::ts_module::expr::Expr::AsyncValueArrow { .. }
    ),
    crate::domain::ts_module::stmt::Stmt::Function(_) => true,
    _ => false,
  }
}

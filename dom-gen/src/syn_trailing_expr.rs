//! `syn_trailing_expr`: the expression a fn body ends in.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// The last statement of `function`'s body, if it is an expression with no `;`.
pub fn syn_trailing_expr(function: &syn::ImplItemFn) -> std::option::Option<&syn::Expr> {
  match function.block.stmts.last() {
    std::option::Option::Some(syn::Stmt::Expr(expr, std::option::Option::None)) => {
      std::option::Option::Some(expr)
    }
    _ => std::option::Option::None,
  }
}

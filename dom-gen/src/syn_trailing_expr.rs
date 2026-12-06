//! `syn_trailing_expr`: the expression a fn body ends in.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The last statement of `function`'s body, if it is an expression with no `;`.
pub fn syn_trailing_expr(function: &syn::ImplItemFn) -> std::option::Option<&syn::Expr> {
  match function.block.stmts.last() {
    std::option::Option::Some(syn::Stmt::Expr(expr, std::option::Option::None)) => {
      std::option::Option::Some(expr)
    }
    _ => std::option::Option::None,
  }
}

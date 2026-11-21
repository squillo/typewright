//! `syn_string_literal`: the value of a string-literal expression.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// The string `expr` is, if it is a string literal.
pub fn syn_string_literal(expr: &syn::Expr) -> std::option::Option<std::string::String> {
  match expr {
    syn::Expr::Lit(syn::ExprLit {
      lit: syn::Lit::Str(text),
      ..
    }) => std::option::Option::Some(text.value()),
    _ => std::option::Option::None,
  }
}

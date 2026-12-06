//! `syn_string_literal`: the value of a string-literal expression.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

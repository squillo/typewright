//! `syn_path_end`: the last segment of a path expression.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The last segment's name, if `expr` is a path.
pub fn syn_path_end(expr: &syn::Expr) -> std::option::Option<std::string::String> {
  match expr {
    syn::Expr::Path(path) => path
      .path
      .segments
      .last()
      .map(|segment| segment.ident.to_string()),
    _ => std::option::Option::None,
  }
}

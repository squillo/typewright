//! `syn_path_end`: the last segment of a path expression.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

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

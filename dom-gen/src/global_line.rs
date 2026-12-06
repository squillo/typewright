//! `global_line`: the globals' revision line of a generated file that declares globals as `Block` methods.
//!
//! A generated file is altered by the globals exactly when its items open the globals' `impl` of `Block`, so the
//! line is derived from the items rather than kept by hand, as `function_line` is. A member's write names `Block` too,
//! as `Block<'s, '_, R, At>`, which is not the impl's header.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `items`: the globals' line when they declare `Block` methods, else
/// nothing.
pub fn global_line(items: &str) -> &'static str {
  if items.contains("crate::rust::block::Block<'s, 'b, R, At> {") {
    "//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals): the globals its interface declares, as `Block` methods, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_items_that_declare_globals_get_the_line() {
    // Test: items opening the globals' impl get the line; a member write's `block` parameter, items naming no
    // `Block`, and the empty items of a marker without members, get nothing.
    // Justification: a file whose text the globals did not change must keep its revision history, and every
    // generated write names `Block` as its parameter, so matching the bare name would stamp every writable member's
    // file.
    std::assert!(
      super::global_line("impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place> crate::rust::block::Block<'s, 'b, R, At> {\n")
        .ends_with("the globals its interface declares, as `Block` methods, generated.\n")
    );
    std::assert_eq!(
      super::global_line("block: &mut crate::rust::block::Block<'s, '_, R, At>, value: &Ex<'s, V>"),
      ""
    );
    std::assert_eq!(super::global_line("fn x(&self) -> S;"), "");
    std::assert_eq!(super::global_line(""), "");
  }
}

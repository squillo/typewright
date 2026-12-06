//! `constant_line`: the constants revision line of a generated file whose marker holds constants.
//!
//! A generated file is altered by the constants mechanism exactly when its items name `DomConstant`, so the line is
//! derived from the items rather than kept by hand, as `function_line` is.
//!
//! Revision History
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's ruling "Read by name"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `items`: the constants line when they name `DomConstant`, else
/// nothing.
pub fn constant_line(items: &str) -> &'static str {
  if items.contains("crate::rust::dom_constant::DomConstant<") {
    "//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's rulings \"Read by name\" and \"Upper-case it\"): its constants, as `DomConstant` associated consts, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_items_that_name_a_constant_get_the_line() {
    // Test: items holding a `DomConstant` get the constants line; items naming none, and the empty items of a marker
    // without members or constants, get nothing.
    // Justification: a file whose text the constants mechanism did not change must keep its revision history, or
    // every generated file would claim an edit it never had.
    std::assert!(
      super::constant_line(
        "pub const ELEMENT_NODE: crate::rust::dom_constant::DomConstant<Self> = crate::rust::dom_constant::DomConstant::new(\"ELEMENT_NODE\");"
      )
      .ends_with("its constants, as `DomConstant` associated consts, generated.\n")
    );
    std::assert_eq!(super::constant_line("fn x(&self) -> S;"), "");
    std::assert_eq!(super::constant_line(""), "");
  }
}

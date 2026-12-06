//! `class_read_line`: the class reads' revision line of a generated file that offers a class's statics.
//!
//! A generated file is altered by the class reads exactly when its items name `ClassOf`, so the line is derived from
//! the items rather than kept by hand, as `function_line` is.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `items`: the class reads' line when they name `ClassOf`, else
/// nothing.
pub fn class_read_line(items: &str) -> &'static str {
  if items.contains("crate::rust::class_of::ClassOf<") {
    "//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads): its class's statics, read off `ClassOf`, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_items_that_name_a_class_get_the_line() {
    // Test: items holding the class reads' impl get the line; items naming no class, and the empty items of a marker
    // without members, get nothing.
    // Justification: a file whose text the class reads did not change must keep its revision history, or every
    // generated file would claim an edit it never had.
    std::assert!(
      super::class_read_line(
        "impl<'s> crate::rust::ex::Ex<'s, crate::rust::class_of::ClassOf<crate::rust::dom::net::url::Url>> {"
      )
      .ends_with("its class's statics, read off `ClassOf`, generated.\n")
    );
    std::assert_eq!(
      super::class_read_line("impl crate::rust::instance_class::InstanceClass for Url {}"),
      ""
    );
    std::assert_eq!(super::class_read_line(""), "");
  }
}

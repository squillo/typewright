//! `assignable_line`: the (c)-3 revision line of a generated file whose members take `Assignable` arguments.
//!
//! A generated file is altered by (c)-3 exactly when its items name `Assignable`, so the line is derived from the
//! items rather than kept by hand.
//!
//! Revision History
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `items`: the (c)-3 line when they name `Assignable`, else nothing.
pub fn assignable_line(items: &str) -> &'static str {
  if items.contains("crate::rust::assignable::Assignable<") {
    "//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's \"`Assignable` and `T <: T|null`\" mechanism): its members take `Assignable` arguments, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_items_that_name_assignable_get_the_line() {
    // Test: items with an `Assignable` bound get the (c)-3 line; items with none, and the empty items of a marker
    // without members, get nothing.
    // Justification: a file whose text (c)-3 did not change must keep its revision history, or every generated
    // file would claim an edit it never had.
    std::assert!(
      super::assignable_line("fn set_x<V: crate::rust::assignable::Assignable<S>>(")
        .ends_with("its members take `Assignable` arguments, generated.\n")
    );
    std::assert_eq!(super::assignable_line("fn x(&self) -> S;"), "");
    std::assert_eq!(super::assignable_line(""), "");
  }
}

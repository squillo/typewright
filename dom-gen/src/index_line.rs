//! `index_line`: the revision line of a generated file whose member is an index read.
//!
//! A generated file is altered by the index reads mechanism exactly when one of its members ends in `read_index`, so
//! the line is derived from the items rather than kept by hand, as `function_line` is.
//!
//! Revision History
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) index reads, on the owner's ruling "Plain Ex, like TsArray"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file holding `items`: the index reads line when a member calls `read_index`,
/// else nothing.
pub fn index_line(items: &str) -> &'static str {
  if items.contains("self.read_index(") {
    "//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) index reads, on the owner's ruling \"Plain Ex, like TsArray\"): its index read, `self[index]` as `T | undefined`, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_items_with_an_index_read_get_the_line() {
    // Test: items whose body calls `read_index` get the line; items that only read members, and the empty items of a
    // marker without members, get nothing.
    // Justification: a file whose text this mechanism did not change must keep its revision history, or every
    // generated file would claim an edit it never had.
    std::assert!(
      super::index_line("fn index(&self, index: &I) -> E {\nself.read_index(index)\n}")
        .ends_with("its index read, `self[index]` as `T | undefined`, generated.\n")
    );
    std::assert_eq!(super::index_line("self.read_member(\"length\")"), "");
    std::assert_eq!(super::index_line(""), "");
  }
}

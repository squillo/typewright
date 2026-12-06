//! `tag_line`: the revision line of a generated file whose members take a tag key.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The TagKey revision line when `text` holds a keyed member (its body reads a key's `TagName::NAME`), and nothing
/// otherwise.
pub fn tag_line(text: &str) -> &'static str {
  if text.contains("as crate::rust::tag_name::TagName>::NAME") {
    "//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings \"`TagIn<M>` + first-wins TagKey\", \"Checked ledger\" and \"Required-parameter shapes\"): its members keyed by a tag (`TagIn` for one map, `TagKey` for a lookup), generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_text_with_a_keyed_member_gets_the_line_and_another_does_not() {
    // Test: a body reading `<K as crate::rust::tag_name::TagName>::NAME` gets the line; one that only bounds on
    // `TagKey`, and an empty one, get nothing.
    // Justification: a file's history must say when it changed and why, and only the files that changed.
    std::assert!(
      super::tag_line("Expr::string(<K as crate::rust::tag_name::TagName>::NAME)").ends_with(
        "its members keyed by a tag (`TagIn` for one map, `TagKey` for a lookup), generated.\n"
      )
    );
    std::assert_eq!(super::tag_line("K: crate::rust::tag_key::TagKey"), "");
    std::assert_eq!(super::tag_line(""), "");
  }
}

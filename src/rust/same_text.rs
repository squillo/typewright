//! `same_text`: whether two strings are the same text, as a `const fn`, for the checks the sealed macros run when the
//! consumer's crate is checked.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Whether `left` and `right` hold the same bytes: the comparison `==` makes, which a `const fn` cannot call.
pub(crate) const fn same_text(left: &str, right: &str) -> bool {
  let (left, right) = (left.as_bytes(), right.as_bytes());
  if left.len() != right.len() {
    return false;
  }
  let mut at = 0;
  while at < left.len() {
    if left[at] != right[at] {
      return false;
    }
    at += 1;
  }
  true
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_same_bytes_are_the_same_text() {
    // Test: two equal strings, and two empty ones, are the same; a string and its prefix, either way round, and two
    // strings of one length that differ at the first or at the last byte, are not.
    // Justification: the macros' checks compare an export's or a key's name with another and with the refused names;
    // a comparison that missed a difference would refuse a sound name, and one that missed an equality would let two
    // keys of one name, or a refused name, through to `cargo check`.
    std::assert!(super::same_text("onReady", "onReady"));
    std::assert!(super::same_text("", ""));
    for (left, right) in [
      ("a", "ab"),
      ("ab", "a"),
      ("ab", "bb"),
      ("ab", "aa"),
      ("", "a"),
    ] {
      std::assert!(!super::same_text(left, right), "{left:?} {right:?}");
    }
  }
}

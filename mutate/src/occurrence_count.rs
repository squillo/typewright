//! `occurrence_count`: how many times a literal fragment occurs in a text.
//!
//! Revision History
//! - 2026-10-26T04:50:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The number of occurrences of `needle` in `text` (see `occurrences` for the rules).
pub fn occurrence_count(text: &str, needle: &str) -> usize {
  crate::occurrences::occurrences(text, needle).count()
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_count_is_the_number_of_places_the_traversal_finds() {
    // Test: counts agree with the traversal on several texts, including an empty needle.
    // Justification: the pre-flight compares this count with a row's occurrence; if it counted differently from
    // the thing that later edits the file, a row could pass the pre-flight and fail to apply.
    for (text, needle, expected) in [
      ("x\nx x\nx", "x", 4),
      ("aaa", "aa", 1),
      ("abc", "", 0),
      ("", "a", 0),
    ] {
      std::assert_eq!(
        super::occurrence_count(text, needle),
        expected,
        "{needle:?} in {text:?}"
      );
    }
  }
}

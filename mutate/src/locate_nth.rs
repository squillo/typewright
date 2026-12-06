//! `locate_nth`: where the nth occurrence of a literal fragment sits.
//!
//! Revision History
//! - 2026-10-26T04:50:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The place of the `nth` (1-based) occurrence of `needle` in `text`, or `None` if there are fewer than `nth`
/// (or `nth` is 0, which is not a place).
pub fn locate_nth(
  text: &str,
  needle: &str,
  nth: usize,
) -> std::option::Option<crate::position::Position> {
  if nth == 0 {
    return std::option::Option::None;
  }
  crate::occurrences::occurrences(text, needle).nth(nth - 1)
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_nth_is_found_exactly_up_to_the_count_and_never_past_it() {
    // Test: for a text with 3 occurrences, 1 to 3 are found in order, 0 and 4 are not.
    // Justification: `nth` is 1-based; an off-by-one here edits the wrong place or reports a present fragment
    // as missing, and both read as a mutant that tests the wrong code.
    let text = "ab ab\nab";
    let columns: std::vec::Vec<std::option::Option<(usize, usize)>> = (0..=4)
      .map(|nth| super::locate_nth(text, "ab", nth).map(|p| (p.line, p.column)))
      .collect();
    std::assert_eq!(
      columns,
      std::vec![
        std::option::Option::None,
        std::option::Option::Some((1, 1)),
        std::option::Option::Some((1, 4)),
        std::option::Option::Some((2, 1)),
        std::option::Option::None,
      ]
    );
  }
}

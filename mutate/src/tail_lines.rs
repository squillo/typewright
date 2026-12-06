//! `tail_lines`: the last few lines of a text.
//!
//! For a failed baseline: the shipped tool printed the last 25 lines of the judge's log so the reason is on screen.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The last `count` lines of `text`, in order.
pub fn tail_lines(text: &str, count: usize) -> std::vec::Vec<&str> {
  let lines: std::vec::Vec<&str> = text.lines().collect();
  lines[lines.len().saturating_sub(count)..].to_vec()
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_last_lines_come_back_in_order_and_a_short_text_comes_back_whole() {
    // Test: the last 2 of 5 lines are lines 4 and 5; asking for 10 of 3 gives all 3; asking for 0 gives none; empty text gives none.
    // Justification: an off-by-one here drops the line that says why the baseline failed.
    std::assert_eq!(super::tail_lines("1\n2\n3\n4\n5\n", 2), ["4", "5"]);
    std::assert_eq!(super::tail_lines("1\n2\n3", 10), ["1", "2", "3"]);
    std::assert!(super::tail_lines("1\n2\n", 0).is_empty());
    std::assert!(super::tail_lines("", 3).is_empty());
  }
}

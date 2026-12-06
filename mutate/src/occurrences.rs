//! `occurrences`: every place a literal fragment occurs in a text, in order. THE one traversal.
//!
//! The bash tool counted occurrences twice, in two awk programs that had to agree (once to apply a mutant, once
//! in the pre-flight). Here counting, locating and replacing all start from this iterator, so "the nth
//! occurrence" cannot mean two things.
//!
//! The rules are the awk tool's, kept so the 593 existing rows mean what they meant: the text is split into
//! lines on `\n`; matching is per line and never crosses one; occurrences in a line do not overlap (after a
//! match, searching resumes after it); an empty needle has no occurrences, and a needle containing a newline
//! cannot match, because a line never holds one.
//!
//! Revision History
//! - 2026-10-26T04:50:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T05:30:00Z @AI(typewright-v1 P14 phase 1): dropped the `contains('\n')` guard: matching is per line, so a needle with a newline can never match, and the guard could not change a result (found while planning the mutants).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The occurrences of `needle` in `text`, left to right.
pub fn occurrences<'a>(
  text: &'a str,
  needle: &'a str,
) -> impl std::iter::Iterator<Item = crate::position::Position> + 'a {
  let searchable = !needle.is_empty();
  let mut line_start = 0_usize;
  text.split('\n').enumerate().flat_map(move |(index, line)| {
    let base = line_start;
    line_start += line.len() + 1;
    let found: std::vec::Vec<crate::position::Position> = if searchable {
      line
        .match_indices(needle)
        .map(|(column, _)| crate::position::Position {
          line: index + 1,
          column: column + 1,
          offset: base + column,
        })
        .collect()
    } else {
      std::vec::Vec::new()
    };
    found.into_iter()
  })
}

#[cfg(test)]
mod tests {
  fn found(text: &str, needle: &str) -> std::vec::Vec<(usize, usize, usize)> {
    super::occurrences(text, needle)
      .map(|p| (p.line, p.column, p.offset))
      .collect()
  }

  #[test]
  fn positions_are_line_column_and_offset_in_reading_order() {
    // Test: "ab\nxab ab\n" has "ab" at line 1 col 1 (offset 0), line 2 col 2 (offset 4) and line 2 col 5
    // (offset 7).
    // Justification: the offset is what a replacement cuts at; if it disagreed with the line and column the
    // edit would land in a different place than the one the pre-flight classified.
    std::assert_eq!(
      found("ab\nxab ab\n", "ab"),
      std::vec![(1, 1, 0), (2, 2, 4), (2, 5, 7)]
    );
  }

  #[test]
  fn occurrences_do_not_overlap_and_do_not_cross_a_line() {
    // Test: "aa" in "aaa" occurs once (not twice); "a\nb" has none even though the text holds it; the pattern
    // after a match resumes after the match.
    // Justification: these are the awk tool's rules, and the 593 existing rows were written against them.
    std::assert_eq!(found("aaa", "aa").len(), 1);
    std::assert_eq!(found("aaaa", "aa").len(), 2);
    std::assert_eq!(found("a\nb", "a\nb").len(), 0);
  }

  #[test]
  fn an_empty_needle_and_a_text_without_one_have_none() {
    // Test: the empty needle, a needle that is absent, and the empty text yield nothing.
    // Justification: awk's `index(line, "")` is 0, so an empty fragment matched nowhere; matching "everywhere"
    // would make a row with a missing column apply at an arbitrary place.
    std::assert_eq!(found("abc", "").len(), 0);
    std::assert_eq!(found("abc", "z").len(), 0);
    std::assert_eq!(found("", "a").len(), 0);
  }

  #[test]
  fn a_final_line_without_a_newline_and_multibyte_text_count_bytes() {
    // Test: a match on the last line of a text with no final newline is found; in "é€x" the "x" is at byte
    // column 6 (é is 2 bytes, € is 3).
    // Justification: columns and offsets are BYTES because a replacement slices the string at them; counting
    // characters would cut inside a multi-byte character and panic or corrupt the file.
    std::assert_eq!(found("a\nb", "b"), std::vec![(2, 1, 2)]);
    std::assert_eq!(found("é€x", "x"), std::vec![(1, 6, 5)]);
  }
}

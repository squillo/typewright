//! `FragmentCheck` and `check_fragment`: can a mutant's fragment be applied, and would editing it matter?
//!
//! This is the pre-flight for one row, in one place: the fragment must occur at least `occurrence` times (else
//! the row is STALE: the code it targeted moved), and that occurrence must be real code (else the mutant is a
//! NOOP: it edits a comment or a test and can only "survive").
//!
//! Revision History
//! - 2026-10-26T04:55:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The verdict on one row's fragment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FragmentCheck {
  /// The fragment occurs only `found` time(s), fewer than the row wants.
  Stale {
    /// How many times it does occur.
    found: usize,
  },
  /// The wanted occurrence exists but is not code, so the mutant changes nothing a test runs.
  NoOp {
    /// What kind of place it is (never `Code`).
    position: crate::code_position::CodePosition,
  },
  /// The occurrence exists and is code.
  Sound,
}

/// Checks that `old` occurs at least `occurrence` times in `text` and that the `occurrence`-th is code.
pub fn check_fragment(text: &str, old: &str, occurrence: usize) -> FragmentCheck {
  let found = crate::occurrence_count::occurrence_count(text, old);
  if found < occurrence {
    return FragmentCheck::Stale { found };
  }
  match crate::locate_nth::locate_nth(text, old, occurrence) {
    std::option::Option::None => FragmentCheck::Stale { found },
    std::option::Option::Some(position) => {
      match crate::classify_occurrence::classify_occurrence(text, &position) {
        crate::code_position::CodePosition::Code => FragmentCheck::Sound,
        other => FragmentCheck::NoOp { position: other },
      }
    }
  }
}

#[cfg(test)]
mod tests {
  type Kind = crate::code_position::CodePosition;

  #[test]
  fn a_fragment_that_occurs_in_code_often_enough_is_sound() {
    // Test: the 2nd of two code occurrences is sound.
    // Justification: the ordinary case, the one every working row is.
    std::assert_eq!(
      super::check_fragment("a\nx\nx\n", "x", 2),
      super::FragmentCheck::Sound
    );
  }

  #[test]
  fn too_few_occurrences_is_stale_and_reports_how_many_there_are() {
    // Test: wanting the 3rd of 2 is stale with found 2; a fragment that is gone is stale with found 0; and
    // occurrence 0 is stale (it is not a place).
    // Justification: stale rows are what stopped a 12-hour run at its start; the count is how the author sees
    // whether the code moved a little or vanished.
    std::assert_eq!(
      super::check_fragment("x x", "x", 3),
      super::FragmentCheck::Stale { found: 2 }
    );
    std::assert_eq!(
      super::check_fragment("y", "x", 1),
      super::FragmentCheck::Stale { found: 0 }
    );
    std::assert_eq!(
      super::check_fragment("x", "x", 0),
      super::FragmentCheck::Stale { found: 1 }
    );
  }

  #[test]
  fn the_checked_occurrence_is_the_nth_not_the_first() {
    // Test: with a comment first and code second, occurrence 1 is a NoOp and occurrence 2 is Sound.
    // Justification: this is the exact TB03 case and its repair (the fix was to retarget to occurrence 2).
    let text = "// old\nold();\n";
    std::assert_eq!(
      super::check_fragment(text, "old", 1),
      super::FragmentCheck::NoOp {
        position: Kind::Comment
      }
    );
    std::assert_eq!(
      super::check_fragment(text, "old", 2),
      super::FragmentCheck::Sound
    );
  }

  #[test]
  fn an_occurrence_in_the_test_module_is_a_noop() {
    // Test: an occurrence below `mod tests {` is a NoOp naming the test module.
    // Justification: editing a test is not mutating the code under test.
    std::assert_eq!(
      super::check_fragment("mod tests {\n  x\n}\n", "x", 1),
      super::FragmentCheck::NoOp {
        position: Kind::TestModule
      }
    );
  }
}

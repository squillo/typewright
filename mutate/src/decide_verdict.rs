//! `decide_verdict`: what a judge run means for a mutant, given the row's note. A PURE function.
//!
//! Revision History
//! - 2026-10-26T08:30:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The verdict for a mutant whose judge run was classified as `judged`, and whose row carries `note`.
pub fn decide_verdict(
  judged: crate::judged::Judged,
  note: std::option::Option<&str>,
) -> crate::verdict::Verdict {
  match judged {
    crate::judged::Judged::Failed { tests } => crate::verdict::Verdict::Killed {
      tests,
      stale_note: note.map(std::string::String::from),
    },
    crate::judged::Judged::Passed => match note {
      std::option::Option::Some(note) => crate::verdict::Verdict::Expected {
        note: std::string::String::from(note),
      },
      std::option::Option::None => crate::verdict::Verdict::Survived,
    },
    crate::judged::Judged::DidNotCompile => crate::verdict::Verdict::Invalid,
    crate::judged::Judged::Crashed { reason } => crate::verdict::Verdict::Crashed { reason },
  }
}

#[cfg(test)]
mod tests {
  type Judged = crate::judged::Judged;
  type Verdict = crate::verdict::Verdict;

  #[test]
  fn a_named_failure_is_a_kill_and_a_note_on_it_is_flagged_stale() {
    // Test: Failed with no note is Killed with no stale note; Failed with a note is Killed carrying that note.
    // Justification: a note says the mutant is expected to SURVIVE; if it was killed the note is out of date and
    // must be shown, not dropped.
    let tests = std::vec!["a::b".to_string()];
    std::assert_eq!(
      super::decide_verdict(
        Judged::Failed {
          tests: tests.clone()
        },
        std::option::Option::None
      ),
      Verdict::Killed {
        tests: tests.clone(),
        stale_note: std::option::Option::None
      }
    );
    std::assert_eq!(
      super::decide_verdict(
        Judged::Failed {
          tests: tests.clone()
        },
        std::option::Option::Some("why")
      ),
      Verdict::Killed {
        tests,
        stale_note: std::option::Option::Some("why".to_string())
      }
    );
  }

  #[test]
  fn a_pass_is_a_survivor_unless_the_row_says_it_is_expected() {
    // Test: Passed with no note is Survived; Passed with a note is Expected carrying the note.
    // Justification: this is the one place a survivor is excused, and only by an explicit note on its row.
    std::assert_eq!(
      super::decide_verdict(Judged::Passed, std::option::Option::None),
      Verdict::Survived
    );
    std::assert_eq!(
      super::decide_verdict(Judged::Passed, std::option::Option::Some("equivalent")),
      Verdict::Expected {
        note: "equivalent".to_string()
      }
    );
  }

  #[test]
  fn a_compile_failure_and_a_crash_never_become_a_kill_or_a_survivor() {
    // Test: DidNotCompile is Invalid, and Crashed stays Crashed with its reason, whatever the note.
    // Justification: neither means the tests noticed; a note must not turn an unmeasured mutant into an
    // expected one.
    std::assert_eq!(
      super::decide_verdict(Judged::DidNotCompile, std::option::Option::Some("n")),
      Verdict::Invalid
    );
    std::assert_eq!(
      super::decide_verdict(
        Judged::Crashed {
          reason: "r".to_string()
        },
        std::option::Option::Some("n")
      ),
      Verdict::Crashed {
        reason: "r".to_string()
      }
    );
  }
}

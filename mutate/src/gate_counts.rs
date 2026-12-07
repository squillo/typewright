//! `GateCounts`: the numbers behind a gate's summary line, and whether the gate passed.
//!
//! Counted the way `mutate.sh` counted: a kill (run, served or re-verified) is KILLED, a kill that carries a stale
//! note is also flagged, a not-applied mutant is "stale", and every row is in `total`. `crashed` is new. A gate
//! passes only if nothing survived, nothing was invalid, stale or crashed, and at least one row was judged; a
//! run that measured nothing has not passed. A `Refused` row (the compiler refused it as its row declares) is counted
//! with the kills, and a `RefusalUnmet` row with the invalid ones, so the shape of the counts is unchanged.
//!
//! Revision History
//! - 2026-10-28T10:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:18:03Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): `Refused` is counted with the kills and `RefusalUnmet` with the invalid rows; a new test, appended last.
//! - 2026-12-07T17:26:01Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the test's `Refused` verdict carries an evidence key; every expectation is unchanged.

/// The counts of one gate's rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateCounts {
  /// Every row.
  pub total: usize,
  /// Killed (run, served or re-verified).
  pub killed: usize,
  /// Survived with no note: a gap.
  pub survived: usize,
  /// Survived and the note says why that is fine.
  pub expected: usize,
  /// Did not compile.
  pub invalid: usize,
  /// Could not be applied (the list is stale).
  pub not_applied: usize,
  /// The judge crashed or timed out: not measured.
  pub crashed: usize,
  /// Killed while carrying a note that says it survives.
  pub flagged: usize,
}

impl GateCounts {
  /// The counts of `outcomes`.
  pub fn of(outcomes: &[(std::string::String, crate::row_outcome::RowOutcome)]) -> GateCounts {
    outcomes.iter().fold(
      GateCounts {
        total: 0,
        killed: 0,
        survived: 0,
        expected: 0,
        invalid: 0,
        not_applied: 0,
        crashed: 0,
        flagged: 0,
      },
      |counts, (_, outcome)| {
        let counts = GateCounts {
          total: counts.total + 1,
          ..counts
        };
        match outcome {
          crate::row_outcome::RowOutcome::Served(_)
          | crate::row_outcome::RowOutcome::Reverified(_) => GateCounts {
            killed: counts.killed + 1,
            ..counts
          },
          crate::row_outcome::RowOutcome::Ran(verdict) => match verdict {
            crate::verdict::Verdict::Killed { stale_note, .. } => GateCounts {
              killed: counts.killed + 1,
              flagged: counts.flagged + usize::from(stale_note.is_some()),
              ..counts
            },
            crate::verdict::Verdict::Survived => GateCounts {
              survived: counts.survived + 1,
              ..counts
            },
            crate::verdict::Verdict::Expected { .. } => GateCounts {
              expected: counts.expected + 1,
              ..counts
            },
            crate::verdict::Verdict::Invalid => GateCounts {
              invalid: counts.invalid + 1,
              ..counts
            },
            crate::verdict::Verdict::NotApplied { .. } => GateCounts {
              not_applied: counts.not_applied + 1,
              ..counts
            },
            crate::verdict::Verdict::Crashed { .. } => GateCounts {
              crashed: counts.crashed + 1,
              ..counts
            },
            crate::verdict::Verdict::Refused { .. } => GateCounts {
              killed: counts.killed + 1,
              ..counts
            },
            crate::verdict::Verdict::RefusalUnmet { .. } => GateCounts {
              invalid: counts.invalid + 1,
              ..counts
            },
          },
        }
      },
    )
  }

  /// Whether the gate passed.
  pub fn passed(&self) -> bool {
    self.total > 0
      && self.survived == 0
      && self.invalid == 0
      && self.not_applied == 0
      && self.crashed == 0
  }
}

#[cfg(test)]
mod tests {
  fn ran(
    label: &str,
    verdict: crate::verdict::Verdict,
  ) -> (std::string::String, crate::row_outcome::RowOutcome) {
    (
      label.to_string(),
      crate::row_outcome::RowOutcome::Ran(verdict),
    )
  }

  fn killed(
    label: &str,
    note: std::option::Option<&str>,
  ) -> (std::string::String, crate::row_outcome::RowOutcome) {
    ran(
      label,
      crate::verdict::Verdict::Killed {
        tests: std::vec!["t".to_string()],
        stale_note: note.map(str::to_string),
      },
    )
  }

  #[test]
  fn every_kind_of_row_lands_in_its_own_count() {
    // Test: two kills (one with a stale note), a served kill, a re-verified kill, a survivor, two expected, an
    // invalid, a not-applied and a crash give total 10, killed 4, flagged 1, survived 1, expected 2, invalid 1,
    // not_applied 1, crashed 1.
    // Justification: each count is a column of the summary line the driver and people read.
    let outcomes = std::vec![
      killed("a", std::option::Option::None),
      killed("b", std::option::Option::Some("n")),
      (
        "c".to_string(),
        crate::row_outcome::RowOutcome::Served(std::vec!["t".to_string()])
      ),
      (
        "d".to_string(),
        crate::row_outcome::RowOutcome::Reverified(std::vec!["t".to_string()])
      ),
      ran("e", crate::verdict::Verdict::Survived),
      ran(
        "f",
        crate::verdict::Verdict::Expected {
          note: "n".to_string()
        }
      ),
      ran(
        "g",
        crate::verdict::Verdict::Expected {
          note: "n".to_string()
        }
      ),
      ran("h", crate::verdict::Verdict::Invalid),
      ran(
        "i",
        crate::verdict::Verdict::NotApplied {
          reason: "r".to_string()
        }
      ),
      ran(
        "j",
        crate::verdict::Verdict::Crashed {
          reason: "r".to_string()
        }
      ),
    ];
    std::assert_eq!(
      super::GateCounts::of(&outcomes),
      super::GateCounts {
        total: 10,
        killed: 4,
        survived: 1,
        expected: 2,
        invalid: 1,
        not_applied: 1,
        crashed: 1,
        flagged: 1
      }
    );
  }

  #[test]
  fn a_gate_passes_only_with_something_judged_and_nothing_wrong() {
    // Test: kills and expected survivors pass; each of survivor, invalid, not-applied and crash alone fails; an
    // empty gate fails; a stale-note kill alone still passes (it is reported, not failed).
    // Justification: the pass rule is the gate. `crashed` is the new way to fail: not measured is not passed.
    let pass = std::vec![
      killed("a", std::option::Option::None),
      ran(
        "b",
        crate::verdict::Verdict::Expected {
          note: "n".to_string()
        }
      )
    ];
    std::assert!(super::GateCounts::of(&pass).passed());
    std::assert!(super::GateCounts::of(&[killed("a", std::option::Option::Some("n"))]).passed());
    for bad in [
      crate::verdict::Verdict::Survived,
      crate::verdict::Verdict::Invalid,
      crate::verdict::Verdict::NotApplied {
        reason: "r".to_string(),
      },
      crate::verdict::Verdict::Crashed {
        reason: "r".to_string(),
      },
    ] {
      let outcomes = std::vec![
        killed("a", std::option::Option::None),
        ran("b", bad.clone())
      ];
      std::assert!(!super::GateCounts::of(&outcomes).passed(), "{bad:?}");
    }
    std::assert!(!super::GateCounts::of(&[]).passed());
  }
  #[test]
  fn a_refusal_counts_as_a_kill_and_an_unmet_refusal_as_invalid() {
    // Test: one Refused row and one RefusalUnmet row give total 2, killed 1, invalid 1, nothing else; the Refused row
    // alone passes the gate and the RefusalUnmet row fails it, beside a kill.
    // Justification: the ruling: a refusal is counted with the kills and the gate holds; a declaration that this run
    // did not show (another compile error, or a stale refusal that compiled) fails the gate.
    let refused = ran(
      "r",
      crate::verdict::Verdict::Refused {
        code: "E0599".to_string(),
        file: "src/a.rs".to_string(),
        evidence: crate::key::Key::of(b"e"),
      },
    );
    let unmet = ran(
      "u",
      crate::verdict::Verdict::RefusalUnmet {
        reason: "r".to_string(),
        tests: std::vec::Vec::new(),
      },
    );
    std::assert_eq!(
      super::GateCounts::of(&[refused.clone(), unmet.clone()]),
      super::GateCounts {
        total: 2,
        killed: 1,
        survived: 0,
        expected: 0,
        invalid: 1,
        not_applied: 0,
        crashed: 0,
        flagged: 0
      }
    );
    std::assert!(super::GateCounts::of(std::slice::from_ref(&refused)).passed());
    std::assert!(!super::GateCounts::of(&[killed("a", std::option::Option::None), unmet]).passed());
  }
}

//! `HitRate`: how many of a gate's mutants the ledger answered, as the line every run prints.
//!
//! SQUILLO_BOOK ch15 §235: "a cache with no measured hit rate is an unverified performance claim. Ship the
//! instrument with the cache or ship neither." This is the instrument. Every run says how many kills were
//! SERVED (not run), how many were run, what share that is, and how many records were present and untrustworthy.
//! It is rendering only, which is why it is the one module the instrument's identity leaves out
//! (`INSTRUMENT_EXCLUDED`).
//!
//! Revision History
//! - 2026-10-28T00:25:00Z @AI(PRD-875-EXT P14 phase 3): NEW.

/// The counts behind the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitRate {
  /// Kills served from the ledger.
  pub served: usize,
  /// Mutants that were run.
  pub run: usize,
  /// Records that were present and untrustworthy (they are among the run ones).
  pub unreadable: usize,
}

impl HitRate {
  /// The counts of `parts`.
  pub fn of(parts: &crate::partition::Partition) -> HitRate {
    HitRate {
      served: parts.served.len(),
      run: parts.to_run.len(),
      unreadable: parts.unreadable.len(),
    }
  }

  /// `ledger: S served, R run (P%), U unreadable`, with P rounded to the nearest whole percent of S out of S + R, or
  /// `n/a` when there was nothing to do.
  pub fn render(&self) -> std::string::String {
    let total = self.served + self.run;
    let share = if total == 0 {
      std::string::String::from("n/a")
    } else {
      std::format!("{}%", (self.served * 200 + total) / (2 * total))
    };
    std::format!(
      "ledger: {} served, {} run ({share}), {} unreadable",
      self.served,
      self.run,
      self.unreadable
    )
  }
}

#[cfg(test)]
mod tests {
  fn line(served: usize, run: usize, unreadable: usize) -> std::string::String {
    super::HitRate {
      served,
      run,
      unreadable,
    }
    .render()
  }

  #[test]
  fn the_line_has_the_three_counts_and_the_rounded_share() {
    // Test: 3 served and 1 run is 75%; 2 of 3 rounds to 67%; 1 of 3 to 33%; 1 of 8 (12.5) to 13%; all served is
    // 100% and none served is 0%; the unreadable count is printed as given.
    // Justification: this line is the measured hit rate §235 requires; the arithmetic must be right at the
    // roundings, not just at the easy cases.
    std::assert_eq!(line(3, 1, 0), "ledger: 3 served, 1 run (75%), 0 unreadable");
    std::assert_eq!(line(2, 1, 0), "ledger: 2 served, 1 run (67%), 0 unreadable");
    std::assert_eq!(line(1, 2, 0), "ledger: 1 served, 2 run (33%), 0 unreadable");
    std::assert_eq!(line(1, 7, 0), "ledger: 1 served, 7 run (13%), 0 unreadable");
    std::assert_eq!(
      line(5, 0, 0),
      "ledger: 5 served, 0 run (100%), 0 unreadable"
    );
    std::assert_eq!(line(0, 5, 2), "ledger: 0 served, 5 run (0%), 2 unreadable");
  }

  #[test]
  fn nothing_to_do_is_not_a_division_by_zero() {
    // Test: no served and no run renders `n/a`.
    // Justification: an empty gate must print, not panic.
    std::assert_eq!(line(0, 0, 0), "ledger: 0 served, 0 run (n/a), 0 unreadable");
  }

  #[test]
  fn the_counts_come_from_the_partition() {
    // Test: a partition with 1 served, 2 to run (one of them unreadable) gives served 1, run 2, unreadable 1.
    // Justification: `of` is the only way the runner builds the line.
    let row = crate::mutant_row::MutantRow {
      label: "x".to_string(),
      file: "f".to_string(),
      old: "a".to_string(),
      new: "b".to_string(),
      occurrence: 1,
      note: std::option::Option::None,
    };
    let rows = [row.clone(), row.clone(), row];
    let counter = std::cell::Cell::new(0);
    let parts = crate::partition::Partition::of(&rows, |_| {
      counter.set(counter.get() + 1);
      match counter.get() {
        1 => crate::lookup::Lookup::Hit(crate::ledger_record::LedgerRecord {
          key: crate::key::Key::of(b"k"),
          base: crate::key::Key::of(b"b"),
          label: "x".to_string(),
          tests: std::vec!["t".to_string()],
          unix_seconds: 1,
        }),
        2 => crate::lookup::Lookup::Unreadable("why".to_string()),
        _ => crate::lookup::Lookup::Miss,
      }
    });
    std::assert_eq!(
      super::HitRate::of(&parts),
      super::HitRate {
        served: 1,
        run: 2,
        unreadable: 1
      }
    );
  }
}

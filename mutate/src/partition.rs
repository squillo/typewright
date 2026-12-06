//! `Partition`: a gate's rows split into those the ledger already answers and those that must run.
//!
//! Pure over a lookup FUNCTION, so it is tested without a disk and the runner passes `ledger_get` composed with
//! `mutant_key`. A `Hit` is SERVED (a kill recorded earlier, not run now); a `Miss` runs; an `Unreadable` runs too,
//! and is kept with its reason so the report can say the ledger has damage. Order within each list is the rows'
//! order, so resuming a gate runs its mutants in the same order a fresh run would.
//!
//! Revision History
//! - 2026-10-28T00:25:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The result of asking the ledger about every row of a gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Partition<'a> {
  /// Rows with a valid recorded kill, with the record that answered.
  pub served: std::vec::Vec<(
    &'a crate::mutant_row::MutantRow,
    crate::ledger_record::LedgerRecord,
  )>,
  /// Rows that must be run (a miss or an unreadable record), in order.
  pub to_run: std::vec::Vec<&'a crate::mutant_row::MutantRow>,
  /// The rows whose record was present and untrustworthy (they are also in `to_run`), with why.
  pub unreadable: std::vec::Vec<(&'a crate::mutant_row::MutantRow, std::string::String)>,
}

impl<'a> Partition<'a> {
  /// Asks `lookup` about each of `rows`.
  pub fn of(
    rows: &'a [crate::mutant_row::MutantRow],
    lookup: impl Fn(&crate::mutant_row::MutantRow) -> crate::lookup::Lookup,
  ) -> Partition<'a> {
    rows.iter().fold(
      Partition {
        served: std::vec::Vec::new(),
        to_run: std::vec::Vec::new(),
        unreadable: std::vec::Vec::new(),
      },
      |mut parts, row| {
        match lookup(row) {
          crate::lookup::Lookup::Hit(record) => parts.served.push((row, record)),
          crate::lookup::Lookup::Miss => parts.to_run.push(row),
          crate::lookup::Lookup::Unreadable(reason) => {
            parts.to_run.push(row);
            parts.unreadable.push((row, reason));
          }
        }
        parts
      },
    )
  }
}

#[cfg(test)]
mod tests {
  fn row(label: &str) -> crate::mutant_row::MutantRow {
    crate::mutant_row::MutantRow {
      label: label.to_string(),
      file: "f".to_string(),
      old: "a".to_string(),
      new: "b".to_string(),
      occurrence: 1,
      note: std::option::Option::None,
    }
  }

  fn record(label: &str) -> crate::ledger_record::LedgerRecord {
    crate::ledger_record::LedgerRecord {
      key: crate::key::Key::of(label.as_bytes()),
      base: crate::key::Key::of(b"b"),
      label: label.to_string(),
      tests: std::vec!["t".to_string()],
      unix_seconds: 1,
    }
  }

  fn lookup(row: &crate::mutant_row::MutantRow) -> crate::lookup::Lookup {
    match row.label.as_str() {
      "hit1" | "hit2" => crate::lookup::Lookup::Hit(record(&row.label)),
      "bad" => crate::lookup::Lookup::Unreadable("damaged".to_string()),
      _ => crate::lookup::Lookup::Miss,
    }
  }

  #[test]
  fn rows_split_into_served_to_run_and_unreadable_keeping_their_order() {
    // Test: rows hit1, miss1, bad, hit2, miss2 give served [hit1, hit2] with their records, to_run [miss1, bad,
    // miss2] (the unreadable one runs), and unreadable [bad] with its reason.
    // Justification: this is the resume decision. An unreadable record must cost a re-run and be reported, and
    // the order must be the list's.
    let rows = [
      row("hit1"),
      row("miss1"),
      row("bad"),
      row("hit2"),
      row("miss2"),
    ];
    let parts = super::Partition::of(&rows, lookup);
    std::assert_eq!(
      parts
        .served
        .iter()
        .map(|(r, rec)| (r.label.as_str(), rec.label.as_str()))
        .collect::<std::vec::Vec<_>>(),
      [("hit1", "hit1"), ("hit2", "hit2")]
    );
    std::assert_eq!(
      parts
        .to_run
        .iter()
        .map(|r| r.label.as_str())
        .collect::<std::vec::Vec<_>>(),
      ["miss1", "bad", "miss2"]
    );
    std::assert_eq!(
      parts
        .unreadable
        .iter()
        .map(|(r, why)| (r.label.as_str(), why.as_str()))
        .collect::<std::vec::Vec<_>>(),
      [("bad", "damaged")]
    );
  }

  #[test]
  fn all_hits_none_and_no_rows_are_each_handled() {
    // Test: only hits serve everything and run nothing; only misses run everything and serve nothing; no rows give
    // three empty lists.
    // Justification: the boundaries of resume: a fully cached gate, a cold gate, and an empty list.
    let hits = [row("hit1"), row("hit2")];
    let all = super::Partition::of(&hits, lookup);
    std::assert_eq!(
      (all.served.len(), all.to_run.len(), all.unreadable.len()),
      (2, 0, 0)
    );
    let misses = [row("a"), row("b")];
    let none = super::Partition::of(&misses, lookup);
    std::assert_eq!(
      (none.served.len(), none.to_run.len(), none.unreadable.len()),
      (0, 2, 0)
    );
    let empty = super::Partition::of(&[], lookup);
    std::assert_eq!(
      (
        empty.served.len(),
        empty.to_run.len(),
        empty.unreadable.len()
      ),
      (0, 0, 0)
    );
  }
}

//! `RowVerdict`: what a mutant list says about one row, as the receipt commits to it.
//!
//! A row with a note is EXPECTED to survive (the note says why); a row without one must be KILLED. The verdict is a
//! function of the list alone, never of the ledger, so a fresh clone (which has no ledger) computes the same word as
//! the machine that wrote the receipt. A row that has a note leaves no ledger record, so nothing could evidence it
//! anyway. A row whose note DECLARES a refusal (`refuses <CODE> <FILE>`, see `Refusal`) is `refused`: the receipt counts
//! it with the kills (its `killed` field) and its word in the row digest is `refused`. Its evidence is a refusal record
//! (`RefusalRecord`), which the receipt names on a `refusal` line.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:18:52Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): `Refused`, the verdict of a row whose note declares a refusal, with the word `refused`, appended last; a new test, appended last.
//! - 2026-12-07T16:36:14Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the module note says a refused row's evidence is a refusal record the receipt names (documentation only; no code changed).

/// The verdict the list gives a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowVerdict {
  /// The row has no note: the suite is expected to kill it.
  Killed,
  /// The row has a note saying why it is expected to survive.
  Expected,
  /// The row's note declares that the compiler refuses the mutant (`Refusal`); counted with the kills.
  Refused,
}

impl RowVerdict {
  /// The verdict of `row`: `Refused` when its note declares a refusal, `Expected` when it has another note, `Killed`
  /// when it has none.
  pub fn of(row: &crate::mutant_row::MutantRow) -> RowVerdict {
    if row
      .note
      .as_deref()
      .and_then(crate::refusal::Refusal::parse)
      .is_some()
    {
      RowVerdict::Refused
    } else if row.note.is_some() {
      RowVerdict::Expected
    } else {
      RowVerdict::Killed
    }
  }

  /// The word the row digest and the messages use for this verdict.
  pub fn word(self) -> &'static str {
    match self {
      RowVerdict::Killed => "killed",
      RowVerdict::Expected => "expected",
      RowVerdict::Refused => "refused",
    }
  }
}

#[cfg(test)]
mod tests {
  fn row(note: std::option::Option<&str>) -> crate::mutant_row::MutantRow {
    crate::mutant_row::MutantRow {
      label: "X01-one".to_string(),
      file: "src/a.rs".to_string(),
      old: "a + b".to_string(),
      new: "a - b".to_string(),
      occurrence: 1,
      note: note.map(|text| text.to_string()),
    }
  }

  #[test]
  fn a_row_with_a_note_is_expected_and_a_row_without_one_is_killed() {
    // Test: a hand-built row with a note gives `Expected`; the same row with no note gives `Killed`.
    // Justification: the verdict word is inside every row digest. Inverting this one test of `note` would turn
    // every killed row into an expected one and the other way round, and a receipt would then vouch for rows the
    // list never marked as surviving.
    std::assert_eq!(
      super::RowVerdict::of(&row(std::option::Option::Some("why it survives"))),
      super::RowVerdict::Expected
    );
    std::assert_eq!(
      super::RowVerdict::of(&row(std::option::Option::None)),
      super::RowVerdict::Killed
    );
  }

  #[test]
  fn the_two_verdict_words_are_exactly_killed_and_expected() {
    // Test: `Killed.word()` is `killed` and `Expected.word()` is `expected`, and the two differ.
    // Justification: the word is part of the bytes a row digest hashes, and an auditor recomputes that digest
    // outside the crate with `printf` and `shasum`, so the spelling is a published constant.
    std::assert_eq!(super::RowVerdict::Killed.word(), "killed");
    std::assert_eq!(super::RowVerdict::Expected.word(), "expected");
    std::assert_ne!(
      super::RowVerdict::Killed.word(),
      super::RowVerdict::Expected.word()
    );
  }

  #[test]
  fn list_lines_ending_in_a_dash_or_in_text_give_killed_and_expected() {
    // Test: a list line whose sixth column is `-` parses to a row with no note and gives `Killed`; a line whose
    // sixth column is a reason, a reason holding a tab, or a lone double dash parses with a note and gives
    // `Expected`.
    // Justification: the dash is the list's spelling of "no note" (`MutantRow::parse`). The verdict must follow the
    // PARSED row, so a note that merely looks like a dash is still a note and a bare dash is never one.
    let verdict = |line: &str| {
      crate::mutant_row::MutantRow::parse(1, line).map(|row| super::RowVerdict::of(&row))
    };
    std::assert_eq!(
      verdict("M1\tf\ta\tb\t1\t-"),
      std::result::Result::Ok(super::RowVerdict::Killed)
    );
    std::assert_eq!(
      verdict("M1\tf\ta\tb\t1\twhy it survives"),
      std::result::Result::Ok(super::RowVerdict::Expected)
    );
    std::assert_eq!(
      verdict("M1\tf\ta\tb\t1\twhy\twith a tab"),
      std::result::Result::Ok(super::RowVerdict::Expected)
    );
    std::assert_eq!(
      verdict("M1\tf\ta\tb\t1\t--"),
      std::result::Result::Ok(super::RowVerdict::Expected)
    );
  }
  #[test]
  fn a_row_that_declares_a_refusal_is_refused_and_its_word_is_refused() {
    // Test: a row noted `refuses E0599 src/a.rs` gives `Refused`, whose word is `refused`, unlike the other two; a
    // note that only mentions the word later (`it refuses E0599 src/a.rs`) is an ordinary note, `Expected`.
    // Justification: the word is in the row digest an auditor recomputes, and a refusal must never be read as an
    // excuse to survive, nor an excuse as a refusal.
    std::assert_eq!(
      super::RowVerdict::of(&row(std::option::Option::Some("refuses E0599 src/a.rs"))),
      super::RowVerdict::Refused
    );
    std::assert_eq!(
      super::RowVerdict::of(&row(std::option::Option::Some("it refuses E0599 src/a.rs"))),
      super::RowVerdict::Expected
    );
    std::assert_eq!(super::RowVerdict::Refused.word(), "refused");
    std::assert_ne!(
      super::RowVerdict::Refused.word(),
      super::RowVerdict::Killed.word()
    );
    std::assert_ne!(
      super::RowVerdict::Refused.word(),
      super::RowVerdict::Expected.word()
    );
  }
}

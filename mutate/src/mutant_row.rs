//! `MutantRow`: one line of a mutant list, validated.
//!
//! Six tab-separated columns: `label  file  old  new  occurrence  note`. `file` is relative to the repository
//! root. `old` is a LITERAL one-line fragment (no pattern) replaced by `new` at its `occurrence`-th place in the
//! file (1-based). A `note` other than `-` says why the mutant is EXPECTED to survive, unless its first word is
//! `refuses`: then it declares that the compiler rejects the mutant (`Refusal`), and must be exactly
//! `refuses <CODE> <FILE>` or the row is refused (`ListError::BadRefusal`). The sixth column takes the
//! rest of the line, as the bash tool's `read` did, so a note may contain a tab.
//!
//! Stricter than the bash tool in three ways, each a mutant that would have tested nothing: an empty column is a
//! refusal (bash's `read` collapsed it and shifted the fields), an occurrence of 0 is a refusal (bash applied
//! nothing and the mutant "survived"), and the row is checked as one value, not as a loop's side effects.
//!
//! Revision History
//! - 2026-10-26T04:40:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:19:30Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): a note whose first word is `refuses` must be a well-formed refusal (`ListError::BadRefusal` otherwise); a new test, appended last.

/// The names of the six columns, in order.
const COLUMN_NAMES: [&str; 6] = ["label", "file", "old", "new", "occurrence", "note"];

/// One validated mutant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutantRow {
  /// The mutant's name; unique within its list.
  pub label: std::string::String,
  /// The file to edit, relative to the repository root.
  pub file: std::string::String,
  /// The fragment to replace (literal, one line).
  pub old: std::string::String,
  /// What to replace it with.
  pub new: std::string::String,
  /// Which occurrence of `old` in `file` (1-based, at least 1).
  pub occurrence: usize,
  /// Why this mutant is expected to survive; `None` for the column's `-`.
  pub note: std::option::Option<std::string::String>,
}

impl MutantRow {
  /// Parses `line` (the `line_number`-th of its list, for the error).
  ///
  /// ```
  /// let row = typewright_mutate::mutant_row::MutantRow::parse(1, "M1\tsrc/a.rs\tx + 1\tx - 1\t2\t-")?;
  /// assert_eq!(row.occurrence, 2);
  /// assert_eq!(row.note, None);
  /// # Ok::<(), typewright_mutate::list_error::ListError>(())
  /// ```
  pub fn parse(
    line_number: usize,
    line: &str,
  ) -> std::result::Result<MutantRow, crate::list_error::ListError> {
    let columns: std::vec::Vec<&str> = line.splitn(6, '\t').collect();
    if columns.len() < 6 {
      return std::result::Result::Err(crate::list_error::ListError::TooFewColumns {
        line: line_number,
        found: columns.len(),
      });
    }
    for (index, column) in columns.iter().enumerate() {
      if column.is_empty() {
        return std::result::Result::Err(crate::list_error::ListError::EmptyColumn {
          line: line_number,
          column: index + 1,
          name: COLUMN_NAMES[index],
        });
      }
    }
    let occurrence = match columns[4].parse::<usize>() {
      std::result::Result::Ok(number) if number >= 1 => number,
      _ => {
        return std::result::Result::Err(crate::list_error::ListError::BadOccurrence {
          line: line_number,
          text: std::string::String::from(columns[4]),
        });
      }
    };
    if crate::refusal::Refusal::is_declared(columns[5])
      && crate::refusal::Refusal::parse(columns[5]).is_none()
    {
      return std::result::Result::Err(crate::list_error::ListError::BadRefusal {
        line: line_number,
        text: std::string::String::from(columns[5]),
      });
    }
    std::result::Result::Ok(MutantRow {
      label: std::string::String::from(columns[0]),
      file: std::string::String::from(columns[1]),
      old: std::string::String::from(columns[2]),
      new: std::string::String::from(columns[3]),
      occurrence,
      note: if columns[5] == "-" {
        std::option::Option::None
      } else {
        std::option::Option::Some(std::string::String::from(columns[5]))
      },
    })
  }
}

#[cfg(test)]
mod tests {
  type Error = crate::list_error::ListError;

  #[test]
  fn a_well_formed_row_reads_every_column_and_keeps_leading_spaces_in_a_fragment() {
    // Test: six columns parse to the six fields; `-` is no note and any other text is the note; a fragment
    // with leading spaces (indentation) keeps them.
    // Justification: fragments are source lines, and the indentation is part of what makes one unique; the
    // bash tool kept spaces because its field separator was the tab only, and so must this.
    let row = super::MutantRow::parse(
      7,
      "K1\tsrc/a.rs\t    if x {\t    if false {\t3\twhy it survives",
    );
    std::assert_eq!(
      row,
      std::result::Result::Ok(super::MutantRow {
        label: "K1".to_string(),
        file: "src/a.rs".to_string(),
        old: "    if x {".to_string(),
        new: "    if false {".to_string(),
        occurrence: 3,
        note: std::option::Option::Some("why it survives".to_string()),
      })
    );
    let plain = super::MutantRow::parse(1, "K2\tf\ta\tb\t1\t-");
    std::assert_eq!(
      plain.map(|row| row.note),
      std::result::Result::Ok(std::option::Option::None)
    );
  }

  #[test]
  fn the_note_takes_the_rest_of_the_line_tabs_included() {
    // Test: a seventh tab-separated piece is part of the note, not a seventh column.
    // Justification: the bash `read` gave the last variable the remainder; a note with a tab in it is a note.
    let row = super::MutantRow::parse(1, "K\tf\ta\tb\t1\tfirst\tsecond");
    std::assert_eq!(
      row.map(|row| row.note),
      std::result::Result::Ok(std::option::Option::Some("first\tsecond".to_string()))
    );
  }

  #[test]
  fn too_few_columns_are_refused_with_the_count() {
    // Test: five columns, one column and an empty line each fail, naming the line and how many were found.
    // Justification: a short row would otherwise read its note from nothing.
    std::assert_eq!(
      super::MutantRow::parse(4, "K\tf\ta\tb\t1"),
      std::result::Result::Err(Error::TooFewColumns { line: 4, found: 5 })
    );
    std::assert_eq!(
      super::MutantRow::parse(5, "K"),
      std::result::Result::Err(Error::TooFewColumns { line: 5, found: 1 })
    );
    std::assert_eq!(
      super::MutantRow::parse(6, ""),
      std::result::Result::Err(Error::TooFewColumns { line: 6, found: 1 })
    );
  }

  #[test]
  fn each_empty_column_is_refused_by_name_and_position() {
    // Test: with each of the six columns empty in turn, the refusal names that column's position and name.
    // Justification: the bash `read` collapsed adjacent tabs, so an empty column silently shifted every field
    // after it; the refusal has to say WHICH column so the list can be fixed.
    let names = ["label", "file", "old", "new", "occurrence", "note"];
    for empty in 0..6 {
      let mut columns = ["K", "f", "a", "b", "1", "-"];
      columns[empty] = "";
      let line = columns.join("\t");
      std::assert_eq!(
        super::MutantRow::parse(9, &line),
        std::result::Result::Err(Error::EmptyColumn {
          line: 9,
          column: empty + 1,
          name: names[empty]
        }),
        "{line:?}"
      );
    }
  }

  #[test]
  fn an_occurrence_must_be_a_whole_number_of_at_least_one() {
    // Test: 0, -1, 1.5, a word and 18446744073709551616 are refused; 1 and 12 are accepted.
    // Justification: occurrence 0 applied nothing in the bash tool, so the mutant "survived" without testing
    // anything; a non-number is a typo; and a number too large to count is not a place in a file.
    for bad in ["0", "-1", "1.5", "two", "18446744073709551616"] {
      std::assert_eq!(
        super::MutantRow::parse(2, &std::format!("K\tf\ta\tb\t{bad}\t-")),
        std::result::Result::Err(Error::BadOccurrence {
          line: 2,
          text: bad.to_string()
        }),
        "{bad}"
      );
    }
    for good in [("1", 1), ("12", 12)] {
      let row = super::MutantRow::parse(2, &std::format!("K\tf\ta\tb\t{}\t-", good.0));
      std::assert_eq!(
        row.map(|row| row.occurrence),
        std::result::Result::Ok(good.1)
      );
    }
  }
  #[test]
  fn a_note_that_begins_with_refuses_must_be_a_well_formed_refusal() {
    // Test: `refuses E0599 src/a.rs` parses and keeps the note; `refuses`, `refuses E599 src/a.rs` and
    // `refuses\tE0599 src/a.rs` are refused as BadRefusal naming the line and the note; `it refuses x` is an ordinary
    // note.
    // Justification: a malformed declaration must never be read as an excuse to survive (an EXPECTED note).
    std::assert_eq!(
      super::MutantRow::parse(3, "K\tf\ta\tb\t1\trefuses E0599 src/a.rs").map(|row| row.note),
      std::result::Result::Ok(std::option::Option::Some(
        "refuses E0599 src/a.rs".to_string()
      ))
    );
    for bad in [
      "refuses",
      "refuses E599 src/a.rs",
      "refuses\tE0599 src/a.rs",
    ] {
      std::assert_eq!(
        super::MutantRow::parse(3, &std::format!("K\tf\ta\tb\t1\t{bad}")),
        std::result::Result::Err(Error::BadRefusal {
          line: 3,
          text: bad.to_string()
        }),
        "{bad:?}"
      );
    }
    std::assert!(super::MutantRow::parse(3, "K\tf\ta\tb\t1\tit refuses x").is_ok());
  }
}

//! `parse_list`: a whole mutant list, validated.
//!
//! Blank lines and lines starting with `#` are skipped. Every other line is a row (`MutantRow::parse`). Labels
//! must be unique within the list: the ledger keys on a mutant, and the bash tool would have run a repeated label
//! twice and reported it twice.
//!
//! Revision History
//! - 2026-10-26T04:55:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T06:20:00Z @AI(typewright-v1 P14 phase 1): a test that lines of only spaces or tabs are blank (gate finding PL01).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The rows of `text`, in order, or the first problem found.
pub fn parse_list(
  text: &str,
) -> std::result::Result<std::vec::Vec<crate::mutant_row::MutantRow>, crate::list_error::ListError>
{
  let mut rows: std::vec::Vec<crate::mutant_row::MutantRow> = std::vec::Vec::new();
  let mut first_seen: std::collections::HashMap<std::string::String, usize> =
    std::collections::HashMap::new();
  for (index, line) in text.split('\n').enumerate() {
    let line_number = index + 1;
    if line.trim().is_empty() || line.starts_with('#') {
      continue;
    }
    let row = crate::mutant_row::MutantRow::parse(line_number, line)?;
    if let std::option::Option::Some(first) = first_seen.get(&row.label) {
      return std::result::Result::Err(crate::list_error::ListError::DuplicateLabel {
        line: line_number,
        label: row.label,
        first: *first,
      });
    }
    first_seen.insert(row.label.clone(), line_number);
    rows.push(row);
  }
  std::result::Result::Ok(rows)
}

#[cfg(test)]
mod tests {
  type Error = crate::list_error::ListError;

  #[test]
  fn comments_and_blank_lines_are_skipped_and_rows_keep_their_order() {
    // Test: a list with a header comment, a blank line and three rows yields the three rows in order.
    // Justification: the real lists open with a comment block, and the order is the order the gate runs.
    let text = "# header\n\nA\tf\tx\ty\t1\t-\nB\tf\tx\ty\t2\t-\n# between\nC\tf\tx\ty\t1\tnote\n";
    let labels: std::vec::Vec<std::string::String> = super::parse_list(text)
      .map(|rows| rows.into_iter().map(|row| row.label).collect())
      .unwrap_or_default();
    std::assert_eq!(
      labels,
      std::vec!["A".to_string(), "B".to_string(), "C".to_string()]
    );
  }

  #[test]
  fn an_empty_list_and_a_list_of_only_comments_are_valid_and_empty() {
    // Test: "" and a comments-only text parse to no rows.
    // Justification: a gate with no mutants is a decision for the caller (fail-closed there), not a parse error.
    std::assert_eq!(
      super::parse_list(""),
      std::result::Result::Ok(std::vec::Vec::new())
    );
    std::assert_eq!(
      super::parse_list("# only\n# comments\n"),
      std::result::Result::Ok(std::vec::Vec::new())
    );
  }

  #[test]
  fn a_bad_row_is_reported_with_its_own_line_number_counting_skipped_lines() {
    // Test: with a comment and a blank line first, a bad row on physical line 4 is reported as line 4.
    // Justification: the author fixes a list by line number in an editor; counting only rows would point at the
    // wrong line.
    let text = "# c\n\nA\tf\tx\ty\t1\t-\nB\tf\tx\ty\t0\t-\n";
    std::assert_eq!(
      super::parse_list(text),
      std::result::Result::Err(Error::BadOccurrence {
        line: 4,
        text: "0".to_string()
      })
    );
  }

  #[test]
  fn a_repeated_label_is_refused_naming_both_lines() {
    // Test: label A on lines 1 and 3 is refused as a duplicate on line 3, first used on line 1.
    // Justification: a ledger keyed by mutant needs unique names; the bash tool never checked.
    let text = "A\tf\tx\ty\t1\t-\nB\tf\tx\ty\t1\t-\nA\tf\tx\ty\t2\t-\n";
    std::assert_eq!(
      super::parse_list(text),
      std::result::Result::Err(Error::DuplicateLabel {
        line: 3,
        label: "A".to_string(),
        first: 1
      })
    );
  }

  #[test]
  fn a_line_of_only_spaces_or_tabs_is_blank_not_a_row() {
    // Test: lines of spaces, of a tab, and of both, between two rows, are skipped.
    // Justification: an editor leaves such lines behind; the shipped tool read the first column of a line like
    // that as an empty label and skipped it, so a strict reading that turned it into a "too few columns" error
    // would reject lists the 17 existing gates accept. (Found by the gate: the `trim` could be dropped unseen.)
    let text = "A\tf\tx\ty\t1\t-\n   \n\t\n \t \nB\tf\tx\ty\t1\t-\n";
    let labels: std::vec::Vec<std::string::String> = super::parse_list(text)
      .map(|rows| rows.into_iter().map(|row| row.label).collect())
      .unwrap_or_default();
    std::assert_eq!(labels, std::vec!["A".to_string(), "B".to_string()]);
  }

  #[test]
  fn a_label_starting_with_a_hash_is_a_comment_not_a_row() {
    // Test: "#A\t..." is skipped like any comment.
    // Justification: the bash tool skipped any line whose first column starts with `#`; a row cannot be
    // commented out any other way, and must keep working that way.
    std::assert_eq!(
      super::parse_list("#A\tf\tx\ty\t1\t-\n"),
      std::result::Result::Ok(std::vec::Vec::new())
    );
  }
}

//! `render_receipt_summary`: the one line a successful receipt check prints.
//!
//! `receipt: N gate(s), M row(s)`, with M summed over EVERY gate. The shell requires this line with a count above
//! zero (`grep -oE 'receipt: [1-9][0-9]* gate\(s\), [1-9][0-9]* row\(s\)'`), the way `verify.sh` requires the
//! `mutate parity:` line, so a verb that checked nothing cannot look like one that checked a tree. The live test
//! prints its own line (`mutate receipt: ...`); this is the verb's.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T17:26:00Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the test receipt names no refusal (`refusals` is empty); no code changed.

/// The summary line of `receipt`: its gate count and the total of its rows.
pub fn render_receipt_summary(receipt: &crate::receipt::Receipt) -> std::string::String {
  let rows = receipt
    .gates
    .iter()
    .fold(0_usize, |total, gate| total.saturating_add(gate.rows));
  std::format!("receipt: {} gate(s), {rows} row(s)", receipt.gates.len())
}

#[cfg(test)]
mod tests {
  fn entry(name: &str, rows: usize) -> crate::gate_entry::GateEntry {
    crate::gate_entry::GateEntry {
      name: name.to_string(),
      list: std::format!("mutants-{name}.tsv"),
      list_digest: crate::key::Key::of(b"list"),
      base: crate::key::Key::of(b"base"),
      rows,
      killed: rows,
      expected: 0,
      judged_by: crate::judged_by::JudgedBy::Runner,
      row_digest: crate::key::Key::of(b"rows"),
    }
  }

  fn receipt(rows: &[usize]) -> crate::receipt::Receipt {
    crate::receipt::Receipt {
      instrument: crate::key::Key::of(b"instrument"),
      toolchain: crate::key::Key::of(b"toolchain"),
      gates: rows
        .iter()
        .enumerate()
        .map(|(index, count)| entry(&std::format!("g{index}"), *count))
        .collect(),
      refusals: std::vec::Vec::new(),
    }
  }

  /// A hand check of `receipt: [1-9][0-9]* gate\(s\), [1-9][0-9]* row\(s\)` (the crate has no regex).
  fn matches_the_shell_pattern(line: &str) -> bool {
    let positive = |digits: &str| {
      !digits.is_empty()
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && !digits.starts_with('0')
    };
    line
      .strip_prefix("receipt: ")
      .and_then(|rest| rest.split_once(" gate(s), "))
      .and_then(|(gates, rest)| rest.strip_suffix(" row(s)").map(|rows| (gates, rows)))
      .is_some_and(|(gates, rows)| positive(gates) && positive(rows))
  }

  #[test]
  fn the_summary_line_is_receipt_colon_n_gate_s_comma_m_row_s() {
    // Test: two gates holding two and one rows give exactly `receipt: 2 gate(s), 3 row(s)`; one gate holding
    // seven rows gives `receipt: 1 gate(s), 7 row(s)`.
    // Justification: the gate count and the row total are different numbers and the words are fixed text; a line
    // that printed the row total as the gate count, or `gates` for `gate(s)`, would not match the pattern the
    // push script greps for.
    std::assert_eq!(
      super::render_receipt_summary(&receipt(&[2, 1])),
      "receipt: 2 gate(s), 3 row(s)"
    );
    std::assert_eq!(
      super::render_receipt_summary(&receipt(&[7])),
      "receipt: 1 gate(s), 7 row(s)"
    );
  }

  #[test]
  fn the_summary_line_matches_the_pattern_verify_sh_and_the_push_script_grep_for() {
    // Test: the lines for 1 gate and 1 row, 10 gates and 100 rows (digits that are zero), and 18 gates and 540
    // rows all pass a hand check of `receipt: [1-9][0-9]* gate\(s\), [1-9][0-9]* row\(s\)`; the hand check itself
    // refuses a zero count, a leading zero, `gates`, and trailing text, so it is not vacuous.
    // Justification: `scripts/verify.sh` and the push script require this line with a count above zero; the
    // crate has no regex, so the pattern is checked by hand, and checked against known-bad lines so a check that
    // accepted everything would be seen.
    for rows in [&[1_usize][..], &[10_usize; 10][..], &[30_usize; 18][..]] {
      let line = super::render_receipt_summary(&receipt(rows));
      std::assert!(matches_the_shell_pattern(&line), "{line}");
    }
    std::assert_eq!(
      super::render_receipt_summary(&receipt(&[10_usize; 10])),
      "receipt: 10 gate(s), 100 row(s)"
    );
    for bad in [
      "receipt: 0 gate(s), 1 row(s)",
      "receipt: 1 gate(s), 0 row(s)",
      "receipt: 01 gate(s), 1 row(s)",
      "receipt: 1 gates, 1 row(s)",
      "receipt: 1 gate(s), 1 rows",
      "receipt: 1 gate(s), 1 row(s) ",
      "mutate receipt: 1 gate(s), 1 row(s)",
    ] {
      std::assert!(!matches_the_shell_pattern(bad), "{bad}");
    }
  }

  #[test]
  fn rows_are_summed_over_every_gate() {
    // Test: gates holding 4, 5 and 6 rows give a total of 15, not the first gate's 4 or the last gate's 6; a
    // gate holding no rows adds nothing and a total larger than `usize` does not panic.
    // Justification: the total is what tells a reader how much a receipt covers; a sum over only the first gate
    // would print a small, plausible number for a receipt that covers eighteen gates.
    std::assert_eq!(
      super::render_receipt_summary(&receipt(&[4, 5, 6])),
      "receipt: 3 gate(s), 15 row(s)"
    );
    std::assert_eq!(
      super::render_receipt_summary(&receipt(&[0, 0, 9])),
      "receipt: 3 gate(s), 9 row(s)"
    );
    std::assert_eq!(
      super::render_receipt_summary(&receipt(&[usize::MAX, 1])),
      std::format!("receipt: 2 gate(s), {} row(s)", usize::MAX)
    );
  }
}

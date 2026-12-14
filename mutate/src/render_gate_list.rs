//! `render_gate_list`: the gate table as text, the same text `mutate-all.sh --list` prints.
//!
//! One header line and one line per gate: name, list, root, lane and the judge's flags (`(every oracle test)` for
//! a judge with none). A test compares it with the shipped tool's own output, so the two cannot drift while both exist.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test's pinned `digest` line is that gate's new judge, `--test suite` and its three skips (PIN CHANGE, by permission).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the test's pinned `digest` line is that gate's new judge, which also skips `typed_backstop::` (PIN CHANGE, under the ruling).

fn line(name: &str, list: &str, root: &str, lane: &str, judge: &str) -> std::string::String {
  std::format!("{name:<11} {list:<26} {root:<8} {lane:<4} {judge}\n")
}

/// The table text for `gates`.
pub fn render_gate_list(gates: &[crate::gate::Gate]) -> std::string::String {
  std::iter::once(line("gate", "list", "root", "lane", "judge"))
    .chain(gates.iter().map(|gate| {
      let judge = if gate.flags.is_empty() {
        std::string::String::from("(every oracle test)")
      } else {
        gate.flags.join(" ")
      };
      line(
        gate.name,
        gate.list,
        gate.root,
        &std::format!("{:?}", gate.lane),
        &judge,
      )
    }))
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_header_and_rows_have_the_shipped_tools_columns() {
    // Test: for the `digest` and `oracle` gates the text is the header line, then `digest` with its judge
    // flags and `oracle` with `(every oracle test)`, in the exact column widths 11, 26, 8 and 4.
    // Justification: scripts and people read this; the widths are part of the format.
    let gates = [crate::gates::GATES[0], crate::gates::GATES[17]];
    std::assert_eq!(
      super::render_gate_list(&gates),
      "gate        list                       root     lane judge\ndigest      mutants-digest.tsv         .        B    --test suite -- --skip book_samples:: --skip examples_tour:: --skip typed_compile_fail:: --skip typed_backstop::\noracle      mutants-oracle.tsv         oracle   A    (every oracle test)\n"
    );
  }

  #[test]
  fn an_empty_table_is_just_the_header() {
    // Test: no gates give only the header line.
    // Justification: the boundary.
    std::assert_eq!(
      super::render_gate_list(&[]),
      "gate        list                       root     lane judge\n"
    );
  }
}

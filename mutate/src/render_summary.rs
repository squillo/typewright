//! `render_summary`: the lines a gate ends with, in the shipped tool's shapes.
//!
//! A blank line, `== N mutants: K KILLED, S SURVIVED, E EXPECTED, I INVALID, A NOT APPLIED, F stale note(s)`, the kill
//! rate when anything counted, the survivors when there are any, and `MUTATION GATE OK` or `MUTATION GATE FAILED`.
//! The count line gains `, C CRASHED` and a `== CRASHED:` line ONLY when something crashed, so a gate with no crash
//! prints byte for byte what `mutate.sh` printed. (The M1 driver reads `MUTATION GATE (OK|FAILED)`.) A refusal is counted
//! in `KILLED`, and ONLY when there is one a line after the count line says how many of the kills were refusals
//! (`== of the K kills, R REFUSED: ...`), so the count line keeps its one shape and `bash_summary` reads it unchanged.
//!
//! Revision History
//! - 2026-10-28T10:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:18:24Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): a refusal is counted in `KILLED`, and a line after the count line, printed only when there is one, says how many; a new test, appended last.
//! - 2026-12-07T17:26:01Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the test's `Refused` verdicts carry an evidence key; every expectation is unchanged.

/// The summary lines for `outcomes`.
pub fn render_summary(
  outcomes: &[(std::string::String, crate::row_outcome::RowOutcome)],
) -> std::vec::Vec<std::string::String> {
  let counts = crate::gate_counts::GateCounts::of(outcomes);
  let labels = |wanted: fn(&crate::verdict::Verdict) -> bool| -> std::string::String {
    outcomes
      .iter()
      .filter(|(_, outcome)| matches!(outcome, crate::row_outcome::RowOutcome::Ran(verdict) if wanted(verdict)))
      .map(|(label, _)| std::format!(" {label}"))
      .collect()
  };
  let crashed_suffix = if counts.crashed > 0 {
    std::format!(", {} CRASHED", counts.crashed)
  } else {
    std::string::String::new()
  };
  let counted = counts.killed + counts.survived;
  let mut lines = std::vec![
    std::string::String::new(),
    std::format!(
      "== {} mutants: {} KILLED, {} SURVIVED, {} EXPECTED, {} INVALID, {} NOT APPLIED, {} stale note(s){crashed_suffix}",
      counts.total,
      counts.killed,
      counts.survived,
      counts.expected,
      counts.invalid,
      counts.not_applied,
      counts.flagged
    ),
  ];
  let refused = outcomes
    .iter()
    .filter(|(_, outcome)| {
      matches!(
        outcome,
        crate::row_outcome::RowOutcome::Ran(crate::verdict::Verdict::Refused { .. })
      )
    })
    .count();
  if refused > 0 {
    lines.push(std::format!(
      "== of the {} kills, {refused} REFUSED: the compiler rejected the mutant with the error, and in the file, its row declares",
      counts.killed
    ));
  }
  if counted > 0 {
    lines.push(std::format!(
      "== kill rate over the mutants that count (killed / (killed + survived)): {} of {counted}",
      counts.killed
    ));
  }
  if counts.survived > 0 {
    lines.push(std::format!(
      "== SURVIVORS:{}",
      labels(|verdict| matches!(verdict, crate::verdict::Verdict::Survived))
    ));
  }
  if counts.crashed > 0 {
    lines.push(std::format!(
      "== CRASHED:{}",
      labels(|verdict| matches!(verdict, crate::verdict::Verdict::Crashed { .. }))
    ));
  }
  lines.push(std::string::String::from(if counts.passed() {
    "MUTATION GATE OK"
  } else {
    "MUTATION GATE FAILED"
  }));
  lines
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

  fn killed(label: &str) -> (std::string::String, crate::row_outcome::RowOutcome) {
    ran(
      label,
      crate::verdict::Verdict::Killed {
        tests: std::vec!["t".to_string()],
        stale_note: std::option::Option::None,
      },
    )
  }

  #[test]
  fn a_passing_gate_prints_exactly_what_the_shipped_tool_printed() {
    // Test: 3 kills (one served) and 1 expected survivor give the blank line, the count line with `0 stale
    // note(s)` and NO crash suffix, the kill rate `3 of 3`, and `MUTATION GATE OK`. The shape is the one in the
    // real output of this repository's gates (`== 283 mutants: 282 KILLED, 0 SURVIVED, 1 EXPECTED, ...`).
    // Justification: scripts read these lines; a passing gate must print the old shape and nothing more.
    let outcomes = std::vec![
      killed("a"),
      killed("b"),
      (
        "c".to_string(),
        crate::row_outcome::RowOutcome::Served(std::vec!["t".to_string()])
      ),
      ran(
        "d",
        crate::verdict::Verdict::Expected {
          note: "n".to_string()
        }
      ),
    ];
    std::assert_eq!(
      super::render_summary(&outcomes),
      [
        "",
        "== 4 mutants: 3 KILLED, 0 SURVIVED, 1 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)",
        "== kill rate over the mutants that count (killed / (killed + survived)): 3 of 3",
        "MUTATION GATE OK",
      ]
    );
  }

  #[test]
  fn survivors_and_crashes_are_listed_by_label_and_fail_the_gate() {
    // Test: one kill, two survivors (`s1`, `s2`) and a crash (`c1`) give the count line with `, 1 CRASHED`, a
    // kill rate of `1 of 3`, `== SURVIVORS: s1 s2`, `== CRASHED: c1`, and `MUTATION GATE FAILED`.
    // Justification: the survivors line is how a person finds the gaps; the crashed line is the new "could not
    // measure" and must name its mutants too.
    let outcomes = std::vec![
      killed("k1"),
      ran("s1", crate::verdict::Verdict::Survived),
      ran(
        "c1",
        crate::verdict::Verdict::Crashed {
          reason: "r".to_string()
        }
      ),
      ran("s2", crate::verdict::Verdict::Survived),
    ];
    std::assert_eq!(
      super::render_summary(&outcomes),
      [
        "",
        "== 4 mutants: 1 KILLED, 2 SURVIVED, 0 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s), 1 CRASHED",
        "== kill rate over the mutants that count (killed / (killed + survived)): 1 of 3",
        "== SURVIVORS: s1 s2",
        "== CRASHED: c1",
        "MUTATION GATE FAILED",
      ]
    );
  }

  #[test]
  fn a_single_counted_mutant_still_gets_its_kill_rate_and_one_survivor_its_survivors_line() {
    // Test: one kill alone prints `1 of 1`; one survivor alone prints `0 of 1` and `== SURVIVORS: only`.
    // Justification: the line appears as soon as ANYTHING counts, and the survivors line as soon as one survives;
    // the other tests here use two or more of each, which cannot tell "more than zero" from "more than one".
    let one_kill = super::render_summary(&[killed("only")]);
    std::assert_eq!(
      one_kill[2],
      "== kill rate over the mutants that count (killed / (killed + survived)): 1 of 1"
    );
    let one_survivor = super::render_summary(&[ran("only", crate::verdict::Verdict::Survived)]);
    std::assert_eq!(
      one_survivor[2],
      "== kill rate over the mutants that count (killed / (killed + survived)): 0 of 1"
    );
    std::assert_eq!(one_survivor[3], "== SURVIVORS: only");
  }

  #[test]
  fn an_empty_gate_has_no_kill_rate_and_fails() {
    // Test: no rows give the blank line, a `0 mutants` count line, and `MUTATION GATE FAILED`, with no kill-rate line.
    // Justification: nothing counted means no rate (no division), and nothing judged is not a pass.
    std::assert_eq!(
      super::render_summary(&[]),
      [
        "",
        "== 0 mutants: 0 KILLED, 0 SURVIVED, 0 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)",
        "MUTATION GATE FAILED",
      ]
    );
  }

  #[test]
  fn a_note_on_a_kill_is_counted_in_the_stale_note_column_and_the_gate_still_passes() {
    // Test: a kill carrying a stale note gives `1 stale note(s)` and `MUTATION GATE OK`.
    // Justification: a stale note is reported, not failed (the shipped tool's rule).
    let outcomes = std::vec![ran(
      "k",
      crate::verdict::Verdict::Killed {
        tests: std::vec!["t".to_string()],
        stale_note: std::option::Option::Some("n".to_string())
      }
    )];
    let lines = super::render_summary(&outcomes);
    std::assert!(
      lines[1].ends_with("0 NOT APPLIED, 1 stale note(s)"),
      "{}",
      lines[1]
    );
    std::assert_eq!(
      lines.last().map(String::as_str),
      std::option::Option::Some("MUTATION GATE OK")
    );
  }
  #[test]
  fn refusals_are_counted_with_the_kills_and_named_on_a_line_of_their_own() {
    // Test: one kill and two refusals give the count line `3 KILLED`, then `== of the 3 kills, 2 REFUSED: ...`, the
    // kill rate `3 of 3`, and `MUTATION GATE OK`.
    // Justification: the ruling counts a refusal with the kills; the extra line keeps the count line's shape (which
    // `bash_summary` parses) while saying how many of the kills the compiler made.
    let refused = |label: &str| {
      ran(
        label,
        crate::verdict::Verdict::Refused {
          code: "E0599".to_string(),
          file: "src/a.rs".to_string(),
          evidence: crate::key::Key::of(b"e"),
        },
      )
    };
    std::assert_eq!(
      super::render_summary(&[killed("a"), refused("b"), refused("c")]),
      [
        "",
        "== 3 mutants: 3 KILLED, 0 SURVIVED, 0 EXPECTED, 0 INVALID, 0 NOT APPLIED, 0 stale note(s)",
        "== of the 3 kills, 2 REFUSED: the compiler rejected the mutant with the error, and in the file, its row declares",
        "== kill rate over the mutants that count (killed / (killed + survived)): 3 of 3",
        "MUTATION GATE OK",
      ]
    );
  }
}

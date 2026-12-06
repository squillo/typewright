//! `render_run_summary`: the lines a whole run ends with: one per gate, then whether all held.
//!
//! `  OK      name        == N mutants: ...` for a gate that passed, `  FAILED  name        see <output>/name.out`
//! for one that did not (the shipped tool's shapes), then `ALL MUTATION GATES OK` or `MUTATION GATES FAILED`. If an
//! outcome that stops the whole run occurred, the last line says which, so a person does not have to guess why the
//! later gates have no output.
//!
//! Revision History
//! - 2026-10-28T13:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The summary lines for `results`, run in `minutes`, with each gate's output in `output` (as it should be shown).
pub fn render_run_summary(
  results: &[crate::gate_result::GateResult],
  minutes: u64,
  output: &str,
) -> std::vec::Vec<std::string::String> {
  let exits: std::vec::Vec<crate::gate_exit::GateExit> =
    results.iter().map(|result| result.exit).collect();
  let overall = crate::run_exit::run_exit(&exits);
  let stopped = crate::run_exit::STOPPING.contains(&overall);
  std::iter::once(std::string::String::new())
    .chain(std::iter::once(std::format!("== summary ({minutes} min)")))
    .chain(results.iter().map(|result| {
      if result.exit == crate::gate_exit::GateExit::Ok {
        std::format!(
          "  OK      {:<11} {}",
          result.name,
          result.summary.as_deref().unwrap_or("")
        )
      } else {
        std::format!(
          "  FAILED  {:<11} see {output}/{}.out",
          result.name,
          result.name
        )
      }
    }))
    .chain(std::iter::once(std::string::String::from(
      if overall == crate::gate_exit::GateExit::Ok {
        "ALL MUTATION GATES OK"
      } else {
        "MUTATION GATES FAILED"
      },
    )))
    .chain(stopped.then(|| {
      std::format!(
        "the run was stopped by {overall:?} (exit {}); gates after it did not run",
        overall.code()
      )
    }))
    .collect()
}

#[cfg(test)]
mod tests {
  fn result(
    name: &str,
    exit: crate::gate_exit::GateExit,
    summary: std::option::Option<&str>,
  ) -> crate::gate_result::GateResult {
    crate::gate_result::GateResult {
      name: name.to_string(),
      exit,
      summary: summary.map(str::to_string),
    }
  }

  #[test]
  fn all_gates_passing_prints_each_summary_line_and_the_all_ok_line() {
    // Test: two passing gates give the blank line, `== summary (7 min)`, two `  OK` lines with the name padded to 11
    // and the gate's own count line, and `ALL MUTATION GATES OK`.
    // Justification: the shapes the M1 driver and people read at the end of a run.
    let results = [
      result(
        "window",
        crate::gate_exit::GateExit::Ok,
        std::option::Option::Some("== 15 mutants: 15 KILLED"),
      ),
      result(
        "oracle",
        crate::gate_exit::GateExit::Ok,
        std::option::Option::Some("== 2 mutants: 2 KILLED"),
      ),
    ];
    std::assert_eq!(
      super::render_run_summary(&results, 7, "target/mutation"),
      [
        "",
        "== summary (7 min)",
        "  OK      window      == 15 mutants: 15 KILLED",
        "  OK      oracle      == 2 mutants: 2 KILLED",
        "ALL MUTATION GATES OK",
      ]
    );
  }

  #[test]
  fn a_failed_gate_points_at_its_output_and_a_stopping_outcome_is_named() {
    // Test: a failed gate gives `  FAILED  name        see target/mutation/name.out`; a gate that ended TreeChanged
    // adds a last line naming it and its exit 5; a run with only an ordinary failure has no such line.
    // Justification: when later gates have no output, the summary must say why.
    let ordinary = [result(
      "window",
      crate::gate_exit::GateExit::Failed,
      std::option::Option::None,
    )];
    let lines = super::render_run_summary(&ordinary, 1, "target/mutation");
    std::assert_eq!(
      lines[2],
      "  FAILED  window      see target/mutation/window.out"
    );
    std::assert_eq!(
      lines.last().map(String::as_str),
      std::option::Option::Some("MUTATION GATES FAILED")
    );
    let torn = [
      result(
        "host",
        crate::gate_exit::GateExit::Ok,
        std::option::Option::Some("== 1 mutants"),
      ),
      result(
        "window",
        crate::gate_exit::GateExit::TreeChanged,
        std::option::Option::None,
      ),
    ];
    let lines = super::render_run_summary(&torn, 2, "out");
    std::assert!(
      lines
        .last()
        .is_some_and(|line| line.contains("TreeChanged") && line.contains("exit 5")),
      "{lines:?}"
    );
    std::assert!(lines.contains(&"MUTATION GATES FAILED".to_string()));
  }
}

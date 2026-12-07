//! `render_row`: the one line a gate prints for a mutant, in the shipped tool's shapes.
//!
//! The M1 driver counts these lines by their first word (`KILLED`, `SURVIVED`, `EXPECTED`, `INVALID`), so every
//! shape the shipped `mutate.sh` printed is kept exactly, and the new outcomes extend it without disturbing it:
//! a kill served from the ledger or re-verified is still a `KILLED` line (with a suffix saying which), and a
//! crashed judge is a new `CRASHED` line that the driver's counts do not include (it is not a kill). A refusal is a
//! `REFUSED` line naming the code and file, and a declared refusal this run did not show is an `INVALID` line saying
//! what happened instead (the bash tool prints the same two shapes).
//!
//! Revision History
//! - 2026-10-28T10:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T13:18:13Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): the `REFUSED` line, and the `INVALID` line of a declared refusal this run did not show; a new test, appended last.
//! - 2026-12-07T17:26:01Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the `REFUSED` line ends `(evidence <64 hex>)`, as the bash tool's does.

/// The line for the mutant `label` with `outcome`.
pub fn render_row(label: &str, outcome: &crate::row_outcome::RowOutcome) -> std::string::String {
  match outcome {
    crate::row_outcome::RowOutcome::Served(tests) => std::format!(
      "KILLED       {label}  by: {}(served from ledger)",
      crate::killers_text::killers_text(tests)
    ),
    crate::row_outcome::RowOutcome::Reverified(tests) => std::format!(
      "KILLED       {label}  by: {}(re-verified)",
      crate::killers_text::killers_text(tests)
    ),
    crate::row_outcome::RowOutcome::Ran(verdict) => match verdict {
      crate::verdict::Verdict::Killed { tests, stale_note } => match stale_note {
        std::option::Option::Some(note) => std::format!(
          "KILLED       {label}  [STALE NOTE: it says this survives: {note}]  by: {}",
          crate::killers_text::killers_text(tests)
        ),
        std::option::Option::None => {
          std::format!(
            "KILLED       {label}  by: {}",
            crate::killers_text::killers_text(tests)
          )
        }
      },
      crate::verdict::Verdict::Survived => {
        std::format!("SURVIVED     {label}   <- the tests did not notice")
      }
      crate::verdict::Verdict::Expected { note } => std::format!("EXPECTED     {label}  ({note})"),
      crate::verdict::Verdict::Invalid => {
        std::format!("INVALID      {label}: did not compile (it tested nothing)")
      }
      crate::verdict::Verdict::NotApplied { reason } => {
        std::format!("NOT APPLIED  {label}: {reason}")
      }
      crate::verdict::Verdict::Crashed { reason } => std::format!("CRASHED      {label}: {reason}"),
      crate::verdict::Verdict::Refused {
        code,
        file,
        evidence,
      } => std::format!(
        "REFUSED      {label}  by: the compiler, {code} at {file} (evidence {})",
        evidence.as_str()
      ),
      crate::verdict::Verdict::RefusalUnmet { reason, tests } => {
        if tests.is_empty() {
          std::format!("INVALID      {label}: {reason}")
        } else {
          std::format!(
            "INVALID      {label}: {reason} by: {}",
            crate::killers_text::killers_text(tests)
          )
        }
      }
    },
  }
}

#[cfg(test)]
mod tests {
  fn ran(verdict: crate::verdict::Verdict) -> crate::row_outcome::RowOutcome {
    crate::row_outcome::RowOutcome::Ran(verdict)
  }

  fn tests(names: &[&str]) -> std::vec::Vec<std::string::String> {
    names.iter().map(|name| name.to_string()).collect()
  }

  #[test]
  fn each_verdict_has_the_shipped_tools_line_character_for_character() {
    // Test: killed, killed with a stale note, survived, expected, invalid and not applied render as the lines
    // `mutate.sh` printed for them. The expected strings were copied from real gate output of this repository
    // (the `by:` list ends with a space because the shipped tool printed one per name).
    // Justification: scripts and the M1 driver match these lines; a shifted column or a changed word breaks them.
    let killed = ran(crate::verdict::Verdict::Killed {
      tests: tests(&[
        "gates::tests::only_the_oracle_is_in_lane_a",
        "gates::tests::the_table_has",
      ]),
      stale_note: std::option::Option::None,
    });
    std::assert_eq!(
      super::render_row("GR01-the-oracle-reads-one-corpus", &killed),
      "KILLED       GR01-the-oracle-reads-one-corpus  by: gates::tests::only_the_oracle_is_in_lane_a gates::tests::the_table_has "
    );
    let stale = ran(crate::verdict::Verdict::Killed {
      tests: tests(&["a::t"]),
      stale_note: std::option::Option::Some("equal at 2".to_string()),
    });
    std::assert_eq!(
      super::render_row("F11", &stale),
      "KILLED       F11  [STALE NOTE: it says this survives: equal at 2]  by: a::t "
    );
    std::assert_eq!(
      super::render_row(
        "RD02-a-missing-final-break-is-accepted",
        &ran(crate::verdict::Verdict::Survived)
      ),
      "SURVIVED     RD02-a-missing-final-break-is-accepted   <- the tests did not notice"
    );
    std::assert_eq!(
      super::render_row(
        "AE03-x",
        &ran(crate::verdict::Verdict::Expected {
          note: "an idempotent write".to_string()
        })
      ),
      "EXPECTED     AE03-x  (an idempotent write)"
    );
    std::assert_eq!(
      super::render_row(
        "TH04-the-tag-is-empty",
        &ran(crate::verdict::Verdict::Invalid)
      ),
      "INVALID      TH04-the-tag-is-empty: did not compile (it tested nothing)"
    );
    std::assert_eq!(
      super::render_row(
        "X09",
        &ran(crate::verdict::Verdict::NotApplied {
          reason: "no file src/a.rs".to_string()
        })
      ),
      "NOT APPLIED  X09: no file src/a.rs"
    );
  }

  #[test]
  fn a_crash_a_served_kill_and_a_reverified_kill_extend_the_shapes_without_disturbing_them() {
    // Test: a crash is a `CRASHED` line (13 columns, like `INVALID`); a served kill is a `KILLED` line ending
    // `(served from ledger)` right after the names; a re-verified kill ends `(re-verified)`.
    // Justification: the driver counts `^KILLED`; a served kill must be counted as one, and a crash must not.
    std::assert_eq!(
      super::render_row(
        "F05-aborts",
        &ran(crate::verdict::Verdict::Crashed {
          reason: "SIGABRT".to_string()
        })
      ),
      "CRASHED      F05-aborts: SIGABRT"
    );
    std::assert_eq!(
      super::render_row(
        "F01",
        &crate::row_outcome::RowOutcome::Served(tests(&["tests::doubles_two"]))
      ),
      "KILLED       F01  by: tests::doubles_two (served from ledger)"
    );
    std::assert_eq!(
      super::render_row(
        "F01",
        &crate::row_outcome::RowOutcome::Reverified(tests(&["tests::doubles_two"]))
      ),
      "KILLED       F01  by: tests::doubles_two (re-verified)"
    );
  }
  #[test]
  fn a_refusal_is_a_refused_line_and_an_unmet_refusal_an_invalid_one() {
    // Test: Refused renders `REFUSED      <label>  by: the compiler, <code> at <file> (evidence <64 hex>)` (13
    // columns, like `KILLED`);
    // RefusalUnmet renders `INVALID      <label>: <reason>`, then ` by: <tests>` when the tests killed it.
    // Justification: `compare` and a reader classify a line by its first word; the bash tool prints these shapes, so
    // the two judges' outputs compare row by row.
    std::assert_eq!(
      super::render_row(
        "X858",
        &ran(crate::verdict::Verdict::Refused {
          code: "E0599".to_string(),
          file: "src/examples/extension_popup.rs".to_string(),
          evidence: crate::key::Key::of(b"e")
        })
      ),
      std::format!(
        "REFUSED      X858  by: the compiler, E0599 at src/examples/extension_popup.rs (evidence {})",
        crate::key::Key::of(b"e").as_str()
      )
    );
    std::assert_eq!(
      super::render_row(
        "X859",
        &ran(crate::verdict::Verdict::RefusalUnmet {
          reason: "compiled".to_string(),
          tests: std::vec::Vec::new()
        })
      ),
      "INVALID      X859: compiled"
    );
    std::assert_eq!(
      super::render_row(
        "X859",
        &ran(crate::verdict::Verdict::RefusalUnmet {
          reason: "compiled".to_string(),
          tests: tests(&["a::t"])
        })
      ),
      "INVALID      X859: compiled by: a::t "
    );
  }
}

//! `run_gate`: one gate, end to end: serve what the ledger knows, run what it does not, and say so as events.
//!
//! In order: the list is read; the gate's inputs are measured (the roots' hashes, kept for the torn-tree guard, and
//! the base key); the ledger is asked about every row (`Partition`), and `--reverify N` picks served kills to run
//! again (`reverify_pick`); the counts are reported (the design book ch15 §235: a cache with no measured hit rate is an
//! unverified claim). THE UNMUTATED BASELINE RUNS ONLY IF SOMETHING MUST RUN (the owner's ruling D3): a served kill
//! exists only because a baseline passed under the same base when it was written, and the write path (`run_row`) is
//! the one place that makes a record, so a fully served gate needs none. Then each row in LIST order: served, or run
//! through `run_row`.
//!
//! It builds NO text: everything it reports is a `GateEvent` (`render_event` words them), so no presentation code is
//! part of what decides a verdict. Returns how the gate ended; an `Err` is a failure of the tool itself
//! (`error_exit` maps it).
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-10-28T15:10:00Z @AI(typewright-v1 P14 phase 4): reports `GateEvent`s instead of lines.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): every mutant is given the gate's first stage; the baseline still runs the full judge alone.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): takes the file port and passes it on.

/// Runs `gate` under `settings`; `judge_environment` is what the judge is given beyond the ambient environment.
pub fn run_gate(
  files: &dyn crate::files_port::FilesPort,
  settings: &crate::run_settings::RunSettings,
  gate: &crate::gate::Gate,
  judge_environment: &[(std::string::String, std::string::String)],
  sink: &mut dyn FnMut(&crate::gate_event::GateEvent),
) -> std::result::Result<crate::gate_exit::GateExit, crate::mutate_error::MutateError> {
  let rows = crate::gate_rows::gate_rows(files, settings, gate)?;
  let measured = crate::measure_gate::measure_gate(files, settings, gate, judge_environment)?;
  let key_of =
    |row: &crate::mutant_row::MutantRow| crate::mutant_key::mutant_key(&measured.base, row);
  let parts = crate::partition::Partition::of(&rows, |row| {
    crate::ledger_get::ledger_get(files, &settings.ledger, &key_of(row))
  });
  let served_keys: std::vec::Vec<(std::string::String, crate::key::Key)> = parts
    .served
    .iter()
    .map(|(row, _)| (row.label.clone(), key_of(row)))
    .collect();
  let picked = crate::reverify_pick::reverify_pick(
    &served_keys,
    settings.reverify,
    settings.now_seconds / 86_400,
  );
  sink(&crate::gate_event::GateEvent::Header {
    list: gate.list.to_string(),
    root: gate.root.to_string(),
  });
  sink(&crate::gate_event::GateEvent::Ledger {
    served: parts.served.len(),
    run: parts.to_run.len(),
    unreadable: parts.unreadable.len(),
  });
  for (row, reason) in &parts.unreadable {
    sink(&crate::gate_event::GateEvent::Unreadable {
      label: row.label.clone(),
      reason: reason.clone(),
    });
  }
  let flags: std::vec::Vec<std::string::String> =
    gate.flags.iter().map(|flag| flag.to_string()).collect();
  let first: std::vec::Vec<std::string::String> =
    gate.first.iter().map(|flag| flag.to_string()).collect();
  let directory = settings.repository.join(gate.root);
  if parts.to_run.is_empty() && picked.is_empty() {
    sink(&crate::gate_event::GateEvent::BaselineSkipped);
  } else {
    match crate::baseline::baseline(&directory, &flags, judge_environment, settings.timeout)? {
      std::option::Option::Some(tail) => {
        sink(&crate::gate_event::GateEvent::BaselineRed(tail));
        return std::result::Result::Ok(crate::gate_exit::GateExit::BaselineRed);
      }
      std::option::Option::None => sink(&crate::gate_event::GateEvent::BaselinePassed),
    }
  }
  let run = crate::gate_run::GateRun {
    settings,
    gate,
    measured: &measured,
    context: crate::mutant_context::MutantContext {
      repository: &settings.repository,
      directory: &directory,
      flags: &flags,
      environment: judge_environment,
      timeout: settings.timeout,
      journal: &settings.journal,
      first: &first,
    },
  };
  let mut outcomes: std::vec::Vec<(std::string::String, crate::row_outcome::RowOutcome)> =
    std::vec::Vec::new();
  for row in &rows {
    let served = parts
      .served
      .iter()
      .find(|(served_row, _)| served_row.label == row.label);
    let reverify = picked.contains(&row.label);
    let outcome = match served {
      std::option::Option::Some((_, record)) if !reverify => {
        crate::row_outcome::RowOutcome::Served(record.tests.clone())
      }
      _ => match crate::run_row::run_row(files, &run, row, &key_of(row), reverify, sink)? {
        crate::row_step::RowStep::Done(outcome) => outcome,
        crate::row_step::RowStep::Stop(exit) => return std::result::Result::Ok(exit),
      },
    };
    sink(&crate::gate_event::GateEvent::Row {
      label: row.label.clone(),
      outcome: outcome.clone(),
    });
    outcomes.push((row.label.clone(), outcome));
  }
  let passed = crate::gate_counts::GateCounts::of(&outcomes).passed();
  sink(&crate::gate_event::GateEvent::Summary(outcomes));
  std::result::Result::Ok(if passed {
    crate::gate_exit::GateExit::Ok
  } else {
    crate::gate_exit::GateExit::Failed
  })
}

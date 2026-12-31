//! `run_row`: runs ONE mutant and decides, in order, what may be believed and what may be recorded.
//!
//! 1. the mutant runs and its file is restored and verified (`run_mutant`); a restore failure is an error, not a verdict;
//! 2. the gate's roots are measured again: if they are not what they were before the first mutant, a sister (or
//!    anything else) edited the tree during the run, so the verdict is about a tree that no longer exists and is
//!    DISCARDED; the gate stops (the design book ch15 §320). Nothing is recorded for this row or any later one;
//! 3. a row chosen for re-verification must have died again: if it did not, the ledger held a false claim, so the
//!    record is REMOVED and the gate stops (a record proven false must not be served again);
//! 4. only now may a verdict become a record, and `kill_record` is the only thing that decides: a named kill. A
//!    refusal becomes a refusal record instead (`RefusalRecord`, under its own key, never served), the evidence
//!    `receipt write` names. A failure to WRITE a record is reported and the run goes on (the ledger is a cache;
//!    losing a write costs a re-run, never a wrong answer).
//!
//! It reports through `GateEvent`s and builds no text.
//!
//! Revision History
//! - 2026-10-28T11:30:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-10-28T15:10:00Z @AI(typewright-v1 P14 phase 4): reports `GateEvent`s instead of lines (presentation moved to `render_event`).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T16:36:49Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): a REFUSED verdict writes its refusal record (`RefusalRecord::to_ledger`) the way a kill writes its record; a failure to write it is reported and the run goes on.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): reads, records and removes ledger records through the file port.

/// Runs `row` (whose key is `key`) in `run`; `reverify` says it was served and is being checked again.
pub fn run_row(
  files: &dyn crate::files_port::FilesPort,
  run: &crate::gate_run::GateRun,
  row: &crate::mutant_row::MutantRow,
  key: &crate::key::Key,
  reverify: bool,
  sink: &mut dyn FnMut(&crate::gate_event::GateEvent),
) -> std::result::Result<crate::row_step::RowStep, crate::mutate_error::MutateError> {
  let verdict = crate::run_mutant::run_mutant(files, &run.context, row)?;
  let after =
    crate::measure_roots::measure_roots(files, &run.settings.repository, run.gate.compiles)?;
  let moved = crate::changed_roots::changed_roots(&run.measured.roots, &after);
  if !moved.is_empty() {
    sink(&crate::gate_event::GateEvent::TreeChanged(moved));
    return std::result::Result::Ok(crate::row_step::RowStep::Stop(
      crate::gate_exit::GateExit::TreeChanged,
    ));
  }
  if reverify {
    return match verdict {
      crate::verdict::Verdict::Killed { tests, .. } => std::result::Result::Ok(
        crate::row_step::RowStep::Done(crate::row_outcome::RowOutcome::Reverified(tests)),
      ),
      other => {
        crate::ledger_remove::ledger_remove(files, &run.settings.ledger, key)?;
        sink(&crate::gate_event::GateEvent::ReverifyFailed {
          label: row.label.clone(),
          ran: other,
        });
        std::result::Result::Ok(crate::row_step::RowStep::Stop(
          crate::gate_exit::GateExit::ReverifyFailed,
        ))
      }
    };
  }
  if let std::option::Option::Some(record) = crate::kill_record::kill_record(
    key,
    &run.measured.base,
    &row.label,
    &verdict,
    run.settings.now_seconds,
  ) && let std::result::Result::Err(error) =
    crate::ledger_put::ledger_put(files, &run.settings.ledger, &record)
  {
    sink(&crate::gate_event::GateEvent::RecordFailed {
      label: row.label.clone(),
      reason: std::format!("{error}"),
    });
  }
  if let std::option::Option::Some(record) = crate::refusal_record::RefusalRecord::of(
    key,
    &run.measured.base,
    run.gate.name,
    &row.label,
    &verdict,
    run.settings.now_seconds,
  ) && let std::result::Result::Err(error) =
    crate::ledger_put::ledger_put(files, &run.settings.ledger, &record.to_ledger())
  {
    sink(&crate::gate_event::GateEvent::RecordFailed {
      label: row.label.clone(),
      reason: std::format!("{error}"),
    });
  }
  std::result::Result::Ok(crate::row_step::RowStep::Done(
    crate::row_outcome::RowOutcome::Ran(verdict),
  ))
}

//! `run_exit`: how a run of several gates ended, from how each gate did.
//!
//! Three outcomes stop the whole run in `run_gates` (a file may be mutated, the tree moved, the ledger lied), and
//! when one occurred it IS the run's exit, in that order of importance. Otherwise any gate that did not pass makes
//! the run `Failed` (a baseline that was red in one gate is that gate's 4, and 1 for the run, as the shipped tool's
//! summary did). No gate at all is `Failed` too: a run that measured nothing has not passed.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The outcomes that end a run at once, most important first.
pub const STOPPING: [crate::gate_exit::GateExit; 3] = [
  crate::gate_exit::GateExit::RestoreFailed,
  crate::gate_exit::GateExit::TreeChanged,
  crate::gate_exit::GateExit::ReverifyFailed,
];

/// The run's exit from its gates' exits.
pub fn run_exit(exits: &[crate::gate_exit::GateExit]) -> crate::gate_exit::GateExit {
  if let std::option::Option::Some(stop) = STOPPING.iter().find(|stop| exits.contains(stop)) {
    return *stop;
  }
  if exits.is_empty()
    || exits
      .iter()
      .any(|exit| *exit != crate::gate_exit::GateExit::Ok)
  {
    return crate::gate_exit::GateExit::Failed;
  }
  crate::gate_exit::GateExit::Ok
}

#[cfg(test)]
mod tests {
  type GateExit = crate::gate_exit::GateExit;

  #[test]
  fn all_passing_is_ok_and_no_gate_at_all_is_not() {
    // Test: three Ok exits give Ok; an empty list gives Failed.
    // Justification: a run that measured nothing must not pass (the shipped tool's `total -eq 0` rule).
    std::assert_eq!(
      super::run_exit(&[GateExit::Ok, GateExit::Ok, GateExit::Ok]),
      GateExit::Ok
    );
    std::assert_eq!(super::run_exit(&[]), GateExit::Failed);
  }

  #[test]
  fn any_gate_that_did_not_pass_makes_the_run_failed() {
    // Test: Failed, Refused, BaselineRed or JournalPending beside Ok exits each give Failed for the run.
    // Justification: only a gate that stops the whole run lends the run its own code; the rest are 1.
    for bad in [
      GateExit::Failed,
      GateExit::Refused,
      GateExit::BaselineRed,
      GateExit::JournalPending,
    ] {
      std::assert_eq!(
        super::run_exit(&[GateExit::Ok, bad, GateExit::Ok]),
        GateExit::Failed,
        "{bad:?}"
      );
    }
  }

  #[test]
  fn a_stopping_outcome_is_the_runs_exit_in_order_of_importance() {
    // Test: RestoreFailed beats TreeChanged beats ReverifyFailed whatever their order in the list, and each beats a
    // plain Failed.
    // Justification: a file left mutated outranks a torn measurement, which outranks a ledger that was wrong.
    std::assert_eq!(
      super::run_exit(&[
        GateExit::ReverifyFailed,
        GateExit::Failed,
        GateExit::TreeChanged,
        GateExit::RestoreFailed
      ]),
      GateExit::RestoreFailed
    );
    std::assert_eq!(
      super::run_exit(&[
        GateExit::ReverifyFailed,
        GateExit::Failed,
        GateExit::TreeChanged
      ]),
      GateExit::TreeChanged
    );
    std::assert_eq!(
      super::run_exit(&[GateExit::Failed, GateExit::ReverifyFailed, GateExit::Ok]),
      GateExit::ReverifyFailed
    );
  }
}

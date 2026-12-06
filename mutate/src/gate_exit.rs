//! `GateExit`: how a gate (or a whole run) ended, as an exit code.
//!
//! 0 to 4 keep the meanings the shipped tool gave them, so a driver that reads them needs no change. 5 to 7 are new,
//! and each is a distinct way of saying "I could not measure" (the design book ch15 §78): never a pass, never folded
//! into 1.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// How a gate or a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateExit {
  /// Every mutant was killed, or survived with a note, and nothing was stale or crashed.
  Ok,
  /// A mutant survived, did not compile, could not be applied, or crashed the judge.
  Failed,
  /// The run was refused before any mutant: an unknown argument, a stale list, another run holds the lock, a tool failed.
  Refused,
  /// A source file may still hold a mutation: stop everything.
  RestoreFailed,
  /// The unmutated tree already fails the judge, so no verdict would mean anything.
  BaselineRed,
  /// The tree changed while the gate ran (a sister's edit): the measurement is torn.
  TreeChanged,
  /// A journal entry is pending: a file may be mutated.
  JournalPending,
  /// A served kill, run again, did not die: the ledger held a false claim.
  ReverifyFailed,
}

impl GateExit {
  /// The process exit code.
  pub fn code(self) -> i32 {
    match self {
      GateExit::Ok => 0,
      GateExit::Failed => 1,
      GateExit::Refused => 2,
      GateExit::RestoreFailed => 3,
      GateExit::BaselineRed => 4,
      GateExit::TreeChanged => 5,
      GateExit::JournalPending => 6,
      GateExit::ReverifyFailed => 7,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_outcome_has_its_own_code_and_zero_to_four_keep_the_shipped_meanings() {
    // Test: Ok 0, Failed 1, Refused 2, RestoreFailed 3, BaselineRed 4, TreeChanged 5, JournalPending 6,
    // ReverifyFailed 7; all eight distinct.
    // Justification: the M1 driver and every script read these. A code shared by two outcomes would make "could
    // not measure" look like something else.
    let all = [
      (super::GateExit::Ok, 0),
      (super::GateExit::Failed, 1),
      (super::GateExit::Refused, 2),
      (super::GateExit::RestoreFailed, 3),
      (super::GateExit::BaselineRed, 4),
      (super::GateExit::TreeChanged, 5),
      (super::GateExit::JournalPending, 6),
      (super::GateExit::ReverifyFailed, 7),
    ];
    for (exit, code) in all {
      std::assert_eq!(exit.code(), code, "{exit:?}");
    }
    let distinct: std::collections::HashSet<i32> =
      all.iter().map(|(exit, _)| exit.code()).collect();
    std::assert_eq!(distinct.len(), 8);
  }
}

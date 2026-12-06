//! `receipt_exit`: the process exit for a set of receipt problems.
//!
//! The numerically LARGEST code among the problems wins, because the codes are ordered by how much they stop:
//! 1 (the receipt says something the tree contradicts), 2 (an input could not be read or used), 5 (the tree moved
//! while it was measured), 6 (a mutation may be live). `GateExit` has no ordering of its own, so the comparison is
//! on `code()`. No problem is `Ok`.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The exit for `problems`: the one with the largest code, or `Ok` when there are none.
pub fn receipt_exit(
  problems: &[crate::receipt_problem::ReceiptProblem],
) -> crate::gate_exit::GateExit {
  problems
    .iter()
    .map(crate::receipt_problem::ReceiptProblem::exit)
    .max_by_key(|exit| exit.code())
    .unwrap_or(crate::gate_exit::GateExit::Ok)
}

#[cfg(test)]
mod tests {
  type Problem = crate::receipt_problem::ReceiptProblem;
  type Exit = crate::gate_exit::GateExit;

  fn exit_one() -> Problem {
    Problem::BaseMismatch {
      gate: "sink".to_string(),
      receipt: "a".to_string(),
      measured: "b".to_string(),
    }
  }

  fn exit_two() -> Problem {
    Problem::Absent {
      path: "/r/mutation-receipt.txt".to_string(),
    }
  }

  fn exit_five() -> Problem {
    Problem::TreeMoved {
      roots: std::vec!["mutate".to_string()],
    }
  }

  fn exit_six() -> Problem {
    Problem::Pending {
      lines: std::vec!["PENDING x".to_string()],
    }
  }

  fn exit_three() -> Problem {
    Problem::Measure {
      gate: "oracle".to_string(),
      error: crate::mutate_error::MutateError::RestoreFailed {
        path: "p".to_string(),
        reason: "r".to_string(),
      },
    }
  }

  #[test]
  fn no_problem_is_exit_ok() {
    // Test: an empty slice gives `Ok`.
    // Justification: `receipt verify` exits 0 only when it found nothing; an empty list that gave any other exit
    // would fail a receipt that is fine, and a list of problems that gave `Ok` would pass one that is not.
    std::assert_eq!(super::receipt_exit(&[]), Exit::Ok);
  }

  #[test]
  fn the_numerically_largest_code_wins_whatever_the_order() {
    // Test: `Pending` (6), `Absent` (2) and `BaseMismatch` (1) together give `JournalPending` in all six orders;
    // `Absent` with `BaseMismatch` give `Refused` in both orders; `Pending` with `TreeMoved` give
    // `JournalPending` in both orders; `Measure` holding a failed restore (3) beats `Absent` (2) in both orders.
    // Justification: the first problem found is not the most severe, and the smallest code is the least severe: a
    // pending journal means a file may still be mutated and must never be reported as a plain mismatch.
    let all = [exit_six(), exit_two(), exit_one()];
    let orders = [
      [0, 1, 2],
      [0, 2, 1],
      [1, 0, 2],
      [1, 2, 0],
      [2, 0, 1],
      [2, 1, 0],
    ];
    for order in orders {
      let problems: std::vec::Vec<Problem> =
        order.iter().map(|index| all[*index].clone()).collect();
      std::assert_eq!(super::receipt_exit(&problems), Exit::JournalPending);
    }
    for pair in [[exit_two(), exit_one()], [exit_one(), exit_two()]] {
      std::assert_eq!(super::receipt_exit(&pair), Exit::Refused);
    }
    for pair in [[exit_six(), exit_five()], [exit_five(), exit_six()]] {
      std::assert_eq!(super::receipt_exit(&pair), Exit::JournalPending);
    }
    for pair in [[exit_three(), exit_two()], [exit_two(), exit_three()]] {
      std::assert_eq!(super::receipt_exit(&pair), Exit::RestoreFailed);
    }
  }

  #[test]
  fn one_problem_gives_its_own_exit() {
    // Test: a single problem of each class gives its own exit: 1 `Failed`, 2 `Refused`, 3 `RestoreFailed` (a
    // `Measure` holding a failed restore), 5 `TreeChanged`, 6 `JournalPending`.
    // Justification: the aggregate must not change what one problem alone means; the push script and the M1
    // driver read these codes, so each class must reach the process unchanged.
    std::assert_eq!(super::receipt_exit(&[exit_one()]), Exit::Failed);
    std::assert_eq!(super::receipt_exit(&[exit_two()]), Exit::Refused);
    std::assert_eq!(super::receipt_exit(&[exit_three()]), Exit::RestoreFailed);
    std::assert_eq!(super::receipt_exit(&[exit_five()]), Exit::TreeChanged);
    std::assert_eq!(super::receipt_exit(&[exit_six()]), Exit::JournalPending);
  }
}

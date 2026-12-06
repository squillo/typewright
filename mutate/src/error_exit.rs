//! `error_exit`: how a failure of the tool itself ends a gate.
//!
//! `RestoreFailed` means a source file may still hold a mutation, which stops everything (exit 3). Every other
//! failure (a command that would not start, an unreadable list, a ledger directory that cannot be made) means the
//! tool could not do its job, so the gate was refused before it could say anything (exit 2).
//!
//! Revision History
//! - 2026-10-28T11:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The exit for `error`.
pub fn error_exit(error: &crate::mutate_error::MutateError) -> crate::gate_exit::GateExit {
  match error {
    crate::mutate_error::MutateError::RestoreFailed { .. } => {
      crate::gate_exit::GateExit::RestoreFailed
    }
    _ => crate::gate_exit::GateExit::Refused,
  }
}

#[cfg(test)]
mod tests {
  fn text(value: &str) -> std::string::String {
    value.to_string()
  }

  #[test]
  fn only_a_failed_restore_stops_everything_and_every_other_failure_is_a_refusal() {
    // Test: RestoreFailed is exit 3; Read, Write, Spawn, Journal and Refused are each exit 2.
    // Justification: the difference is whether a file may be left mutated; getting it wrong either hides that or
    // aborts a run for a missing list.
    std::assert_eq!(
      super::error_exit(&crate::mutate_error::MutateError::RestoreFailed {
        path: text("p"),
        reason: text("r")
      }),
      crate::gate_exit::GateExit::RestoreFailed
    );
    for error in [
      crate::mutate_error::MutateError::Read {
        path: text("p"),
        reason: text("r"),
      },
      crate::mutate_error::MutateError::Write {
        path: text("p"),
        reason: text("r"),
      },
      crate::mutate_error::MutateError::Spawn {
        command: text("c"),
        reason: text("r"),
      },
      crate::mutate_error::MutateError::Journal {
        path: text("p"),
        reason: text("r"),
      },
      crate::mutate_error::MutateError::Refused {
        path: text("p"),
        reason: text("r"),
      },
    ] {
      std::assert_eq!(
        super::error_exit(&error),
        crate::gate_exit::GateExit::Refused,
        "{error:?}"
      );
    }
  }
}

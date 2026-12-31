//! `compare_command`: reads two gate output files and says whether they agree mutant by mutant.
//!
//! The plan's phase 4 check as a command: run a gate with the bash tool and with this one on the same tree, then
//! `typewright-mutate compare bash.out rust.out`. Exit 0 only if at least one mutant was compared and none
//! differs; comparing nothing is not agreement.
//!
//! Revision History
//! - 2026-10-28T13:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): reads both outputs through the file port; its tests run on `MemoryFiles`.

/// Compares the files at `first` and `second`.
pub fn compare_command(
  files: &dyn crate::files_port::FilesPort,
  first: &std::path::Path,
  second: &std::path::Path,
) -> (
  crate::gate_exit::GateExit,
  std::vec::Vec<std::string::String>,
) {
  let read = |path: &std::path::Path| {
    files
      .read_text(path)
      .map_err(|error| std::format!("cannot read {}: {error}", path.display()))
  };
  let (one, two) = match (read(first), read(second)) {
    (std::result::Result::Ok(one), std::result::Result::Ok(two)) => (one, two),
    (std::result::Result::Err(reason), _) | (_, std::result::Result::Err(reason)) => {
      return (crate::gate_exit::GateExit::Refused, std::vec![reason]);
    }
  };
  let comparison = crate::compare_outputs::compare_outputs(&one, &two);
  let agreed = comparison.compared > 0 && comparison.differences.is_empty();
  (
    if agreed {
      crate::gate_exit::GateExit::Ok
    } else {
      crate::gate_exit::GateExit::Failed
    },
    crate::render_comparison::render_comparison(&comparison),
  )
}

#[cfg(test)]
mod tests {
  /// `/c/a.out` holding `first` and `/c/b.out` holding `second`, in memory.
  fn files(first: &str, second: &str) -> crate::memory_files::MemoryFiles {
    let files = crate::memory_files::MemoryFiles::new();
    files.put_file("/c/a.out", first);
    files.put_file("/c/b.out", second);
    files
  }

  #[test]
  fn agreement_is_exit_0_a_difference_is_1_and_comparing_nothing_is_not_agreement() {
    // Test: equal row lines (different tests named) give exit 0; a SURVIVED against a KILLED gives exit 1 with a
    // DIFFERS line; two files with no row lines give exit 1 (nothing compared).
    // Justification: the check passes only when something was compared and everything agreed.
    let (a, b) = (
      std::path::Path::new("/c/a.out"),
      std::path::Path::new("/c/b.out"),
    );
    let held = files(
      "KILLED       X  by: a \n",
      "KILLED       X  by: b (served from ledger)\n",
    );
    std::assert_eq!(
      super::compare_command(&held, a, b).0,
      crate::gate_exit::GateExit::Ok
    );
    let held = files(
      "SURVIVED     X   <- the tests did not notice\n",
      "KILLED       X  by: b \n",
    );
    let (exit, lines) = super::compare_command(&held, a, b);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Failed);
    std::assert!(
      lines[0].starts_with("DIFFERS  X: first SURVIVED / second KILLED"),
      "{lines:?}"
    );
    let held = files("MUTATION GATE OK\n", "MUTATION GATE OK\n");
    std::assert_eq!(
      super::compare_command(&held, a, b).0,
      crate::gate_exit::GateExit::Failed
    );
  }

  #[test]
  fn an_unreadable_file_is_a_refusal_naming_it() {
    // Test: a missing first file, and a missing second file, are each exit 2 with a message naming that file.
    // Justification: a typo in a path must not read as "the outputs differ".
    let held = files("KILLED       X  by: a \n", "");
    let a = std::path::Path::new("/c/a.out");
    let nowhere = std::path::PathBuf::from("/nonexistent/typewright/b.out");
    let (exit, lines) = super::compare_command(&held, a, &nowhere);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Refused);
    std::assert!(
      lines[0].contains("/nonexistent/typewright/b.out"),
      "{lines:?}"
    );
    let (exit, lines) = super::compare_command(&held, &nowhere, a);
    std::assert_eq!(exit, crate::gate_exit::GateExit::Refused);
    std::assert!(
      lines[0].contains("/nonexistent/typewright/b.out"),
      "{lines:?}"
    );
  }
}

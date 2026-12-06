//! `process_alive`: whether a process with this id exists right now.
//!
//! Asks `ps -p <pid>`, which succeeds for any process whatever its owner (`kill -0` fails with "not permitted" for
//! another user's process, which would read as dead and let a live run's lock be stolen). No `unsafe`, no
//! dependency. An id that is reused by an unrelated process reads as alive, which is the safe direction for a lock.
//!
//! Revision History
//! - 2026-10-28T11:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether process `pid` exists.
pub fn process_alive(pid: u32) -> bool {
  std::process::Command::new("ps")
    .args(["-p", &pid.to_string()])
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .status()
    .is_ok_and(|status| status.success())
}

#[cfg(test)]
mod tests {
  #[test]
  fn this_process_is_alive() {
    // Test: our own pid is alive.
    // Justification: the positive control; "not alive" below only means something if "alive" can be answered.
    std::assert!(super::process_alive(std::process::id()));
  }

  #[test]
  fn a_child_that_has_exited_and_been_reaped_is_not_alive() {
    // Test: spawn `true`, wait for it, and its pid is no longer alive.
    // Justification: the stale-lock path depends on telling a dead owner from a live one. (A pid could in principle
    // be reused within microseconds; in practice it is not, and a reuse would only make this test fail loudly.)
    let mut child = std::process::Command::new("true")
      .spawn()
      .unwrap_or_else(|error| std::panic!("cannot spawn `true`: {error}"));
    let pid = child.id();
    std::assert!(child.wait().is_ok());
    std::assert!(!super::process_alive(pid));
  }
}

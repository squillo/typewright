//! `kill_group`: ends a process and everything it started.
//!
//! `Child::kill` ends only the child. A judge is `cargo`, which started `rustc` and then the test binary, and a
//! test that hangs is the grandchild: killing `cargo` alone leaves it spinning and holding the pipe. The command
//! runner starts the judge as the leader of its OWN process group, so signalling the negative of its pid reaches
//! all of them. std has no API for that, so the system `kill` does it (no `unsafe` and no dependency).
//!
//! It returns nothing on purpose: the caller waits for the child either way, and a group that is already gone
//! (the child exited between the time-out and the signal) is not an error worth reporting.
//!
//! Revision History
//! - 2026-10-26T08:45:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-26T09:45:00Z @AI(typewright-v1 P14 phase 2): returns `()` (it returned a `bool` nothing read, which no test could have observed).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Sends SIGKILL to the whole process group led by `leader`.
pub fn kill_group(leader: u32) {
  let _ = std::process::Command::new("kill")
    .args(["-KILL", "--", &std::format!("-{leader}")])
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .status();
}

//! `CommandRun`: what running a command amounted to.
//!
//! Revision History
//! - 2026-10-26T08:45:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-26T12:30:00Z @AI(typewright-v1 P14 phase 2): `leader`, the pid of the command's process group, so a test can ask about THAT group instead of searching every process on the machine.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The result of `run_command`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRun {
  /// The exit code; `None` when the process was ended by a signal (including the one we send on a time-out).
  pub exit_code: std::option::Option<i32>,
  /// Whether we stopped it for running past its time limit.
  pub timed_out: bool,
  /// Everything it wrote to standard output and standard error, in the order it wrote it.
  pub output: std::string::String,
  /// The pid of the process group the command ran in (it led its own group). After a time-out, `kill -0` on the
  /// negative of this tells whether anything of the command is still alive.
  pub leader: u32,
}

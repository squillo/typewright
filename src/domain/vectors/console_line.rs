//! `ConsoleLine`: one line a script wrote to the console, captured by the executor.
//!
//! Recorded in call order. The text is the executor's string form of the call's arguments joined
//! by one space, as a browser console shows them; how each argument becomes text is the executor's
//! (W0-C, HOST-A), so two executors are compared on what they captured, never on a formatter here.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(PRD-875 W0-A): NEW. `level`, `text`.

/// One captured console line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleLine {
  /// Which console method wrote it.
  pub level: crate::domain::vectors::console_level::ConsoleLevel,
  /// The captured text.
  pub text: std::string::String,
}

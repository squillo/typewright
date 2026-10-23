//! `RoundTripVector`: a Rust-declared session and the outcome Rust expects from it.
//!
//! The unit of the generator's acceptance (SQUILLO_BOOK ch15 §527 "The law": a script is accepted
//! only when Rust-declared vectors executed through the one harness return what Rust expected). The
//! executor runs `session` and returns a `SessionOutcome`; how it is compared with `expected` is the
//! runner's (W0-C), never a property of the data.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(PRD-875 W0-A): NEW. `name`, `session`, `expected`.

/// One vector: its name, its session and its expected outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundTripVector {
  /// A short label a failing run reports (free text; it names the case, not a product).
  pub name: std::string::String,
  /// What to run.
  pub session: crate::domain::vectors::script_session::ScriptSession,
  /// What Rust expects the run to observe.
  pub expected: crate::domain::vectors::session_outcome::SessionOutcome,
}

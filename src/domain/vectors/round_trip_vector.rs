//! `RoundTripVector`: a Rust-declared session and the outcome Rust expects from it.
//!
//! The unit of the generator's acceptance (the design book ch15 §527 "The law": a script is accepted
//! only when Rust-declared vectors executed through the one harness return what Rust expected). The
//! executor runs `session` and returns a `SessionOutcome`; how it is compared with `expected` is the
//! runner's (W0-C), never a property of the data.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `name`, `session`, `expected`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

//! `VectorFailure`: why a round-trip vector was NOT accepted.
//!
//! Two ways, and neither is a pass: the harness refused to run the session, or it ran and observed
//! something other than what Rust expected. A mismatch carries BOTH outcomes in full, so the failing
//! field is visible without re-running.
//!
//! Revision History
//! - 2026-10-23T15:45:05Z @AI(PRD-875-EXT P1): NEW.

/// A vector that was not accepted.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum VectorFailure {
  /// The harness refused to run the vector's session.
  #[error("vector `{name}`: the harness refused it: {error}")]
  Refused {
    /// The vector's name.
    name: std::string::String,
    /// The refusal.
    error: crate::harness_error::HarnessError,
  },
  /// The session ran and the outcome differs from the vector's expectation.
  #[error(
    "vector `{name}`: the outcome differs from what Rust expected\n--- expected ---\n{expected:#?}\n--- actual ---\n{actual:#?}"
  )]
  Mismatch {
    /// The vector's name.
    name: std::string::String,
    /// What Rust expected.
    expected: std::boxed::Box<typewright::domain::vectors::session_outcome::SessionOutcome>,
    /// What the run observed.
    actual: std::boxed::Box<typewright::domain::vectors::session_outcome::SessionOutcome>,
  },
}

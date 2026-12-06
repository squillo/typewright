//! `run_vector`: accept a round-trip vector only when its outcome is EXACTLY what Rust expected.
//!
//! This is the design book ch15 §527 "The law" as a function: a script is accepted only when Rust-declared
//! vectors executed through the one harness return what Rust expected. The comparison is whole-value
//! equality on the core's `SessionOutcome` (reads, host, effects, imports, console, refusals), so an
//! unexpected console line or refusal fails the vector as surely as a wrong value.
//!
//! Revision History
//! - 2026-10-23T15:45:05Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Ok` when running `vector.session` returns exactly `vector.expected`.
pub fn run_vector(
  vector: &typewright::domain::vectors::round_trip_vector::RoundTripVector,
) -> std::result::Result<(), crate::vector_failure::VectorFailure> {
  match crate::run_session::run_session(&vector.session) {
    std::result::Result::Err(error) => {
      std::result::Result::Err(crate::vector_failure::VectorFailure::Refused {
        name: vector.name.clone(),
        error,
      })
    }
    std::result::Result::Ok(actual) if actual == vector.expected => std::result::Result::Ok(()),
    std::result::Result::Ok(actual) => {
      std::result::Result::Err(crate::vector_failure::VectorFailure::Mismatch {
        name: vector.name.clone(),
        expected: std::boxed::Box::new(vector.expected.clone()),
        actual: std::boxed::Box::new(actual),
      })
    }
  }
}

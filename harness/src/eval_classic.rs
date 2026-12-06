//! `eval_classic`: run one classic script, naming the stage if it throws.
//!
//! Revision History
//! - 2026-10-23T15:02:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Runs `js` as a classic script.
pub fn eval_classic(
  context: &mut boa_engine::Context,
  stage: &str,
  js: &str,
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  context
    .eval(boa_engine::Source::from_bytes(js))
    .map(|_| ())
    .map_err(|error| crate::harness_error::HarnessError::ScriptFailed {
      stage: std::string::String::from(stage),
      message: crate::describe_error::describe_error(&error, context),
    })
}

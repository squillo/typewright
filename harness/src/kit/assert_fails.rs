//! `assert_fails`: "this run is refused at this stage, saying this", in one call.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Passes when `session`'s run ends in `HarnessError::ScriptFailed` whose stage is exactly `stage`
/// (as the harness names it; `"artifact"` and `"jobs"` are two of its stages) and whose message contains
/// `fragment`. A run that succeeds, another kind of refusal, another stage or a message without the
/// fragment each fail, saying what was found.
pub fn assert_fails(
  session: &typewright::domain::vectors::script_session::ScriptSession,
  stage: &str,
  fragment: &str,
) -> std::result::Result<(), typewright::examples::l0::Failure> {
  match crate::kit::refusal_of::refusal_of(session)? {
    crate::harness_error::HarnessError::ScriptFailed {
      stage: found,
      message,
    } if found == stage && message.contains(fragment) => std::result::Result::Ok(()),
    other => std::result::Result::Err(typewright::examples::l0::Failure::from(std::format!(
      "expected a failure at stage {stage:?} containing {fragment:?}, found: {other}"
    ))),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_rejection_nobody_handles_fails_at_the_jobs_stage_and_another_stage_does_not_match() {
    // Test: `Promise.reject('boom')` with no handler passes for stage `jobs` and fragment `boom`, and fails
    // for another stage or another fragment.
    // Justification: both the stage and the text are part of the claim; matching on either alone would let
    // a different failure pass as the expected one.
    let rejected = typewright::examples::l0::id("Promise").and_then(|promise| {
      typewright::examples::l0::call(
        promise,
        "reject",
        std::vec![typewright::domain::ts_module::expr::Expr::string("boom")],
      )
    });
    let session = rejected.and_then(|call| {
      crate::kit::session_builder::SessionBuilder::classic(std::vec![
        typewright::examples::l0::run(call)
      ])
      .build()
    });
    let session = match session {
      std::result::Result::Ok(session) => session,
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    };
    let pass = super::assert_fails(&session, "jobs", "boom");
    std::assert!(pass.is_ok(), "{pass:?}");
    std::assert!(super::assert_fails(&session, "artifact", "boom").is_err());
    std::assert!(super::assert_fails(&session, "jobs", "bang").is_err());
  }
}

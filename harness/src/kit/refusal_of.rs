//! `refusal_of`: the refusal a session's run ends in.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The harness error `session`'s run ends in. A run that SUCCEEDS fails this helper, with the outcome in
/// the message, so a test that expects a refusal cannot pass on a script that ran.
pub fn refusal_of(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<crate::harness_error::HarnessError, typewright::examples::l0::Failure> {
  match crate::run_session::run_session(session) {
    std::result::Result::Err(error) => std::result::Result::Ok(error),
    std::result::Result::Ok(outcome) => {
      std::result::Result::Err(typewright::examples::l0::Failure::from(std::format!(
        "expected a refusal, the run succeeded: {outcome:?}"
      )))
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_run_that_succeeds_is_not_a_refusal() {
    // Test: an empty script, which runs, makes the helper fail and say the run succeeded.
    // Justification: the helper's whole use is "this must be refused"; returning `Ok` for a run that worked
    // would turn every such test green.
    let session = crate::kit::session_builder::SessionBuilder::classic(std::vec![]).build();
    let found = session.and_then(|session| super::refusal_of(&session));
    match found {
      std::result::Result::Err(message) => {
        std::assert!(
          message.to_string().contains("the run succeeded"),
          "{message}"
        );
      }
      std::result::Result::Ok(error) => std::panic!("refused with {error}"),
    }
  }
}

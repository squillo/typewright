//! `is_undefined`: whether one of a session's reads came back `undefined`.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether the read `path` of `session` is `undefined` when the run ends. `path` must be one of the
/// session's reads, spelled as it was added; asking for a path the session does not read is a failure, not
/// `true`, so a typo cannot pass as "it was undefined".
pub fn is_undefined(
  session: &typewright::domain::vectors::script_session::ScriptSession,
  path: &str,
) -> std::result::Result<bool, typewright::examples::l0::Failure> {
  let outcome = crate::run_session::run_session(session)?;
  match outcome
    .values
    .iter()
    .find(|row| row.path.to_string() == path)
  {
    std::option::Option::Some(row) => std::result::Result::Ok(
      row.value == typewright::domain::vectors::read_value::ReadValue::Undefined,
    ),
    std::option::Option::None => std::result::Result::Err(typewright::examples::l0::Failure::from(
      std::format!("the session does not read `{path}`"),
    )),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_unset_global_is_undefined_a_set_one_is_not_and_an_unread_one_is_a_failure() {
    // Test: of two reads, the one nothing published is undefined and the published one is not; a path the
    // session never reads fails.
    // Justification: the three answers must stay distinct, or a mistyped path would read as "undefined".
    let session = crate::kit::set_global::set_global(
      "set",
      typewright::domain::ts_module::expr::Expr::boolean(true),
    )
    .and_then(|statement| {
      crate::kit::session_builder::SessionBuilder::classic(std::vec![statement])
        .reads(&["set", "unset"])
        .build()
    });
    let session = match session {
      std::result::Result::Ok(session) => session,
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    };
    std::assert_eq!(
      super::is_undefined(&session, "unset").ok(),
      std::option::Option::Some(true)
    );
    std::assert_eq!(
      super::is_undefined(&session, "set").ok(),
      std::option::Option::Some(false)
    );
    std::assert!(super::is_undefined(&session, "never_read").is_err());
  }
}

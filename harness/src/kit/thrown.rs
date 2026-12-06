//! `thrown`: the name and message of what a script throws.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `name` and `message` of the error `body` throws, after `prelude` has run. Fails if `body` does not
/// throw (the handler never runs, so the name reads as `undefined`) or if either is not a string.
pub fn thrown(
  prelude: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
  body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
) -> std::result::Result<
  (std::string::String, std::string::String),
  typewright::examples::l0::Failure,
> {
  let part = |global: &str, property: &str| {
    crate::kit::set_global::set_global(
      global,
      typewright::examples::l0::dot(typewright::examples::l0::id("e")?, property)?,
    )
  };
  let mut all = prelude;
  all.push(crate::kit::caught::caught(
    body,
    std::vec![
      part("thrown_name", "name")?,
      part("thrown_message", "message")?
    ],
  )?);
  let session = crate::kit::session_builder::SessionBuilder::classic(all)
    .reads(&["thrown_name", "thrown_message"])
    .build()?;
  match crate::kit::read_values::read_values(&session)?.as_slice() {
    [
      serde_json::Value::String(name),
      serde_json::Value::String(message),
    ] => std::result::Result::Ok((name.clone(), message.clone())),
    other => std::result::Result::Err(typewright::examples::l0::Failure::from(std::format!(
      "what was thrown read as {other:?}"
    ))),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_refused_publish_is_reported_by_name_and_a_body_that_does_not_throw_fails() {
    // Test: `publish()` with no arguments throws a `TypeError`; a body that throws nothing makes the helper
    // fail and name the read that was undefined.
    // Justification: the helper must tell "threw this" from "did not throw", or a test of a refusal would
    // pass on a call that was accepted.
    let bad =
      crate::kit::publish_call::publish_call(std::vec![]).map(typewright::examples::l0::run);
    match bad.and_then(|statement| super::thrown(std::vec![], std::vec![statement])) {
      std::result::Result::Ok((name, _)) => std::assert_eq!(name, "TypeError"),
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    }
    match super::thrown(std::vec![], std::vec![]) {
      std::result::Result::Err(refusal) => {
        std::assert!(refusal.to_string().contains("thrown_name"), "{refusal}");
      }
      std::result::Result::Ok(found) => std::panic!("thrown {found:?}"),
    }
  }
}

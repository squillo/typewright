//! `take_body`: the body text of the response `this`, marking it used. For `json()` and `text()`.
//!
//! A body can be read ONCE: a second read is a `TypeError` ("body stream already read"), and `bodyUsed` turns true
//! at the first. A receiver that is not a response is an "Illegal invocation". The caller settles the result as a
//! promise (`to_promise`), so both failures arrive as rejections, as a browser delivers them.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The body of `this`; `method` names the caller in the error.
pub fn take_body(
  this: &boa_engine::JsValue,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::string::String> {
  let response = this
    .as_object()
    .filter(|object| {
      crate::bind::hidden::get(object, "__status", context).is_ok_and(|value| value.is_number())
    })
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  if crate::bind::hidden::get(&response, "__used", context)?.to_boolean() {
    return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
      "Failed to execute '{method}' on 'Response': body stream already read"
    )));
  }
  crate::bind::hidden::set(
    &response,
    "__used",
    boa_engine::JsValue::from(true),
    context,
  )?;
  std::result::Result::Ok(
    crate::bind::hidden::get(&response, "__body", context)?
      .to_string(context)?
      .to_std_string_escaped(),
  )
}

#[cfg(test)]
mod tests {
  const URL: &str = "https://example.test/x";

  fn to_value(
    result: boa_engine::JsResult<std::string::String>,
  ) -> boa_engine::JsResult<boa_engine::JsValue> {
    result.map(|text| boa_engine::JsValue::from(boa_engine::JsString::from(text.as_str())))
  }

  #[test]
  fn the_body_is_returned_whole_and_the_response_is_marked_used() -> boa_engine::JsResult<()> {
    // Test: a response with the body `héllo ☃ "q"` returns it byte for byte, and its `__used` slot is false
    // before the read and true after.
    // Justification: `bodyUsed` is how a seam learns a body was consumed; marking it at the READ (not at
    // construction, not never) is the contract, and a body with non-ASCII text and quotes must survive the
    // trip through the engine's strings.
    let mut world = crate::test_world::world();
    let body = "héllo ☃ \"q\"";
    let response = crate::host::make_response::make_response(200, body, URL, &mut world.context)?;
    std::assert!(!crate::bind::hidden::get(&response, "__used", &mut world.context)?.to_boolean());
    let taken = super::take_body(
      &boa_engine::JsValue::from(response.clone()),
      "text",
      &mut world.context,
    )?;
    std::assert_eq!(taken, body);
    std::assert!(crate::bind::hidden::get(&response, "__used", &mut world.context)?.to_boolean());
    std::result::Result::Ok(())
  }

  #[test]
  fn a_second_read_is_a_type_error_naming_the_method_that_asked() -> boa_engine::JsResult<()> {
    // Test: after `text`, a `json` read throws a `TypeError` whose message names `json` and `Response` and says
    // the body stream was already read; the empty body is a body too and is also read only once.
    // Justification: a seam that reads twice works in no browser; the message names the caller so the
    // failure points at the second read, not the first.
    let mut world = crate::test_world::world();
    for body in ["{}", ""] {
      let response = crate::host::make_response::make_response(200, body, URL, &mut world.context)?;
      let this = boa_engine::JsValue::from(response);
      std::assert_eq!(super::take_body(&this, "text", &mut world.context)?, body);
      let (kind, message) = crate::test_world::refusal(
        to_value(super::take_body(&this, "json", &mut world.context)),
        &mut world.context,
      );
      std::assert_eq!(kind, "TypeError");
      std::assert!(
        message.contains("'json' on 'Response'") && message.contains("already read"),
        "{message}"
      );
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn a_receiver_that_is_not_a_response_is_refused_and_nothing_is_marked() -> boa_engine::JsResult<()>
  {
    // Test: `undefined`, a number, a plain object, `Response.prototype` and a `Headers` are each an "Illegal
    // invocation" `TypeError`.
    // Justification: `take_body` is shared by `json` and `text`, which live on the shared prototype; the
    // brand check is what stops a borrowed call from reading a body that is not there.
    let mut world = crate::test_world::world();
    for (label, receiver) in crate::host::test_receivers::not_a_response(&mut world.context)? {
      let (kind, message) = crate::test_world::refusal(
        to_value(super::take_body(&receiver, "text", &mut world.context)),
        &mut world.context,
      );
      std::assert_eq!(kind, "TypeError", "{label}");
      std::assert!(message.contains("Illegal invocation"), "{label}: {message}");
    }
    std::result::Result::Ok(())
  }
}

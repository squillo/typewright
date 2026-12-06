//! `response.text()`: a promise for the body as a string; the body is read once.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `Response.prototype.text`.
pub fn response_text(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let result = crate::host::take_body::take_body(this, "text", context)
    .map(|text| boa_engine::JsValue::from(boa_engine::JsString::from(text.as_str())));
  crate::host::to_promise::to_promise(result, context)
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_body_is_a_fulfilled_promise_of_its_text_and_every_failure_is_a_rejection()
  -> boa_engine::JsResult<()> {
    // Test: the body `a "b" ☃` fulfils with exactly that text; a second read and a foreign receiver each
    // reject (the native returns `Ok`), the first with "already read" and the second with "Illegal invocation".
    // Justification: `text()` is the raw body, unparsed and unescaped, delivered through a promise; its
    // failures are rejections for the same reason `fetch`'s are.
    let mut world = crate::test_world::world();
    let this = boa_engine::JsValue::from(crate::host::make_response::make_response(
      200,
      "a \"b\" ☃",
      "https://example.test/x",
      &mut world.context,
    )?);
    let text = crate::test_world::fulfilled(super::response_text(&this, &[], &mut world.context));
    std::assert_eq!(
      text.as_string().map(|text| text.to_std_string_escaped()),
      std::option::Option::Some(std::string::String::from("a \"b\" ☃"))
    );
    let (kind, message) = crate::test_world::rejection(
      super::response_text(&this, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(kind, "TypeError");
    std::assert!(message.contains("already read"), "{message}");
    let foreign = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (_, message) = crate::test_world::rejection(
      super::response_text(&foreign, &[], &mut world.context),
      &mut world.context,
    );
    std::assert!(message.contains("Illegal invocation"), "{message}");
    std::result::Result::Ok(())
  }
}

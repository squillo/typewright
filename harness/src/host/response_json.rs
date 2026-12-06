//! `response.json()`: a promise for the body parsed as JSON; the body is read once.
//!
//! Parsed by the engine's own `JSON.parse` (the realm's intrinsic, so a script that replaced `globalThis.JSON`
//! cannot change what a response parses to). Invalid JSON rejects with the engine's `SyntaxError`.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `Response.prototype.json`.
pub fn response_json(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let parsed = (|| {
    let text = crate::host::take_body::take_body(this, "json", context)?;
    let json = context.intrinsics().objects().json();
    let parse = json.get(boa_engine::JsString::from("parse"), context)?;
    let parse = parse.as_callable().ok_or_else(|| {
      crate::host::type_error::type_error("the engine's JSON.parse is not callable")
    })?;
    parse.call(
      &boa_engine::JsValue::from(json.clone()),
      &[boa_engine::JsValue::from(boa_engine::JsString::from(
        text.as_str(),
      ))],
      context,
    )
  })();
  crate::host::to_promise::to_promise(parsed, context)
}

#[cfg(test)]
mod tests {
  fn response(
    body: &str,
    world: &mut crate::test_world::World,
  ) -> boa_engine::JsResult<boa_engine::JsValue> {
    crate::host::make_response::make_response(
      200,
      body,
      "https://example.test/x",
      &mut world.context,
    )
    .map(boa_engine::JsValue::from)
  }

  #[test]
  fn a_json_body_is_parsed_by_the_engine_into_a_fulfilled_promise() -> boa_engine::JsResult<()> {
    // Test: `{"answer":42}` fulfils with an object whose `answer` is 42.
    // Justification: this is the engine's own `JSON.parse`, so numbers, nesting and escapes behave as they
    // do for a page; the value arrives through a promise, as `json()` delivers it.
    let mut world = crate::test_world::world();
    let this = response("{\"answer\":42}", &mut world)?;
    let value = crate::test_world::fulfilled(super::response_json(&this, &[], &mut world.context));
    let answer = value
      .as_object()
      .map(|object| object.get(boa_engine::JsString::from("answer"), &mut world.context))
      .transpose()?;
    std::assert_eq!(
      answer.and_then(|answer| answer.as_number()),
      std::option::Option::Some(42.0)
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn every_failure_is_a_rejection_and_json_never_throws() -> boa_engine::JsResult<()> {
    // Test: an invalid body rejects with a `SyntaxError`; a second read rejects with a `TypeError`; a receiver
    // that is not a response rejects with "Illegal invocation"; the native itself returns `Ok` each time.
    // Justification: the shipped seams `.catch` a failed `json()`; a synchronous throw would skip that.
    let mut world = crate::test_world::world();
    let bad = response("not json", &mut world)?;
    let (kind, _) = crate::test_world::rejection(
      super::response_json(&bad, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(kind, "SyntaxError");
    let (kind, message) = crate::test_world::rejection(
      super::response_json(&bad, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(kind, "TypeError");
    std::assert!(message.contains("already read"), "{message}");
    let foreign = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (kind, message) = crate::test_world::rejection(
      super::response_json(&foreign, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(kind, "TypeError");
    std::assert!(message.contains("Illegal invocation"), "{message}");
    std::result::Result::Ok(())
  }
}

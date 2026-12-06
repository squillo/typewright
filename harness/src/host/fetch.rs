//! `fetch(input, init)`: the global, answering from the session's scripted rows and nothing else.
//!
//! It NEVER reaches a network. It returns a promise that settles with what `fetch_response` decides: a `Response`
//! for a scripted request, a rejection for a failed one (including a missing argument, which a browser also
//! reports as a rejection, not a throw). The request is recorded in the effect log and a refusal in the outcome,
//! so the vector sees what the script sent and what the host declined.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `fetch`.
pub fn fetch(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let result =
    crate::host::fetch_response::fetch_response(arguments, context).map(boa_engine::JsValue::from);
  crate::host::to_promise::to_promise(result, context)
}

#[cfg(test)]
mod tests {
  fn call(
    world: &mut crate::test_world::World,
    arguments: &[boa_engine::JsValue],
  ) -> boa_engine::JsResult<boa_engine::JsValue> {
    super::fetch(
      &boa_engine::JsValue::undefined(),
      arguments,
      &mut world.context,
    )
  }

  fn string(text: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(text))
  }

  #[test]
  fn a_scripted_request_is_a_promise_of_a_response() -> boa_engine::JsResult<()> {
    // Test: with a row for `https://example.test/a`, `fetch('/a')` returns a fulfilled promise whose value is
    // an object whose prototype is `Response.prototype`.
    // Justification: this is the whole success path of the global: argument to URL to row to a `Response`
    // the script's `.then` receives.
    let mut world = crate::test_world::world_serving(std::vec![crate::test_world::row(
      typewright::domain::vectors::host::fetch_method::FetchMethod::Get,
      "https://example.test/a",
      200,
      "ok",
    )]);
    let result = call(&mut world, &[string("/a")]);
    let value = crate::test_world::fulfilled(result);
    let prototype = crate::host::registry::entry("Response", &mut world.context)?;
    std::assert!(
      value
        .as_object()
        .and_then(|response| response.prototype())
        .is_some_and(|found| boa_engine::JsObject::equals(&found, &prototype))
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn every_failure_is_a_rejection_and_the_global_never_throws() {
    // Test: no argument, an unparseable URL, an unscripted request and a GET with a body each return a REJECTED
    // promise (the native itself returns `Ok`), with the TypeError each names.
    // Justification: `fetch` reports every failure through the promise; a synchronous throw would skip the
    // seam's `.catch` and surface as an uncaught error from a call a browser makes safely.
    let mut world = crate::test_world::world();
    let with_body = {
      let mut initializer = boa_engine::object::ObjectInitializer::new(&mut world.context);
      initializer.property(
        boa_engine::JsString::from("body"),
        string("b"),
        boa_engine::property::Attribute::all(),
      );
      boa_engine::JsValue::from(initializer.build())
    };
    for (arguments, wanted) in [
      (std::vec![], "1 argument required"),
      (std::vec![string("http://")], "Failed to parse URL"),
      (std::vec![string("/nowhere")], "Failed to fetch"),
      (std::vec![string("/x"), with_body], "cannot have body"),
    ] {
      let (kind, message) =
        crate::test_world::rejection(call(&mut world, &arguments), &mut world.context);
      std::assert_eq!(kind, "TypeError", "{wanted}");
      std::assert!(message.contains(wanted), "{wanted}: {message}");
    }
  }
}

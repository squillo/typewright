//! `to_promise`: a promise settled with `result`: fulfilled with the value, or rejected with the error.
//!
//! A promise-returning operation of the platform never throws: every failure, including a receiver of the wrong
//! type and a bad argument, arrives as a REJECTED promise (WebIDL). So `fetch`, `json()` and `text()` compute
//! their result in a plain function and settle it here.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A promise holding `result`.
pub fn to_promise(
  result: boa_engine::JsResult<boa_engine::JsValue>,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  match result {
    std::result::Result::Ok(value) => {
      boa_engine::object::builtins::JsPromise::resolve(value, context)
        .map(boa_engine::JsValue::from)
    }
    std::result::Result::Err(error) => {
      boa_engine::object::builtins::JsPromise::reject(error, context).map(boa_engine::JsValue::from)
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_success_is_a_fulfilled_promise_holding_the_value() -> boa_engine::JsResult<()> {
    // Test: `Ok(42)` becomes an already-fulfilled promise of 42.
    // Justification: `fetch` and the body readers settle through this; the value must arrive unchanged.
    let mut world = crate::test_world::world();
    let promise = super::to_promise(
      std::result::Result::Ok(boa_engine::JsValue::from(42)),
      &mut world.context,
    );
    std::assert_eq!(
      crate::test_world::fulfilled(promise).as_number(),
      std::option::Option::Some(42.0)
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_failure_is_a_rejected_promise_holding_the_error_not_a_thrown_one() -> boa_engine::JsResult<()>
  {
    // Test: `Err(TypeError "boom")` becomes an already-rejected promise whose reason is that `TypeError`; the
    // function itself returns `Ok`.
    // Justification: `fetch` never throws synchronously; a failure is a rejection, so the seam's `.catch`
    // runs. A conversion that propagated the error would throw out of `fetch(...)` instead.
    let mut world = crate::test_world::world();
    let promise = super::to_promise(
      std::result::Result::Err(crate::host::type_error::type_error("boom")),
      &mut world.context,
    );
    let (kind, message) = crate::test_world::rejection(promise, &mut world.context);
    std::assert_eq!((kind.as_str(), message.as_str()), ("TypeError", "boom"));
    std::result::Result::Ok(())
  }
}

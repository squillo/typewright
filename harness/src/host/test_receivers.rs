//! `test_receivers`: the values a brand-checked native must refuse as `this`, for unit tests of `Response` and `Headers`.
//!
//! A native lives on a shared prototype, so a script can borrow it (`Headers.prototype.get.call(x)`). Each
//! native must refuse every receiver that is not its own interface with an "Illegal invocation" `TypeError`, and
//! the receivers worth trying are the same set each time: a plain object, the interface's own prototype, a
//! primitive, and (the case a shared hidden-slot name would let through) an instance of the SIBLING interface.
//! Compiled for tests only.
//!
//! Revision History
//! - 2026-10-24T23:55:00Z @AI(PRD-875-EXT P1): NEW.

/// Receivers that are not a `Response`, each with a label for the failure message.
pub(crate) fn not_a_response(
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<(&'static str, boa_engine::JsValue)>> {
  std::result::Result::Ok(std::vec![
    ("undefined", boa_engine::JsValue::undefined()),
    ("a number", boa_engine::JsValue::from(1)),
    (
      "a plain object",
      boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto())
    ),
    (
      "Response.prototype",
      boa_engine::JsValue::from(crate::host::registry::entry("Response", context)?)
    ),
    (
      "a Headers",
      boa_engine::JsValue::from(crate::host::make_headers::make_headers(context)?)
    ),
  ])
}

/// Receivers that are not a `Headers`, each with a label for the failure message.
pub(crate) fn not_a_headers(
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<(&'static str, boa_engine::JsValue)>> {
  std::result::Result::Ok(std::vec![
    ("undefined", boa_engine::JsValue::undefined()),
    ("a number", boa_engine::JsValue::from(1)),
    (
      "a plain object",
      boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto())
    ),
    (
      "Headers.prototype",
      boa_engine::JsValue::from(crate::host::registry::entry("Headers", context)?)
    ),
    (
      "a Response",
      boa_engine::JsValue::from(crate::host::make_response::make_response(
        200,
        "",
        "https://example.test/",
        context,
      )?)
    ),
  ])
}

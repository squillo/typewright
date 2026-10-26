//! `headers.get(name)`: the value of a response header, or `null`.
//!
//! A scripted response has no headers (see `make_headers`), so this answers `null` for every name. The argument
//! is required (a missing one is a `TypeError`) and the receiver must be a `Headers` object.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(PRD-875-EXT P1): the brand is the hidden `__is_headers` slot (a `Response` holds a `__headers` slot of its own and used to pass); unit tests.

/// The native `Headers.prototype.get`.
pub fn headers_get(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  this
    .as_object()
    .filter(|object| {
      crate::dom::hidden::get(object, "__is_headers", context).is_ok_and(|value| value.to_boolean())
    })
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  crate::host::required_string::required_string(arguments, 0, 1, "Headers", "get", context)?;
  std::result::Result::Ok(boa_engine::JsValue::null())
}

#[cfg(test)]
mod tests {
  fn string(text: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(text))
  }

  #[test]
  fn every_name_is_absent_from_an_empty_headers() -> boa_engine::JsResult<()> {
    // Test: `get` answers `null` for a lower-case name, the same name capitalised, the empty string and a
    // name that was never set; `undefined` is looked up as the name "undefined", not refused.
    // Justification: a scripted response has no headers, so `null` is the true answer for every name, and
    // a missing value is `null` (never `undefined`) in the standard: a seam's `=== null` check depends on it.
    let mut world = crate::dom::test_world::world();
    let headers =
      boa_engine::JsValue::from(crate::host::make_headers::make_headers(&mut world.context)?);
    for argument in [
      string("content-type"),
      string("Content-Type"),
      string(""),
      string("x-never-set"),
      boa_engine::JsValue::undefined(),
    ] {
      let value = super::headers_get(&headers, &[argument], &mut world.context)?;
      std::assert!(value.is_null(), "{value:?}");
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn the_name_is_required() -> boa_engine::JsResult<()> {
    // Test: `get()` with no argument is a `TypeError` that names `get`, `Headers` and the missing argument.
    // Justification: the standard requires one argument; a host that answered `null` would pass a seam
    // that forgot the name and fail in every browser.
    let mut world = crate::dom::test_world::world();
    let headers =
      boa_engine::JsValue::from(crate::host::make_headers::make_headers(&mut world.context)?);
    let (kind, message) = crate::dom::test_world::refusal(
      super::headers_get(&headers, &[], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(kind, "TypeError");
    std::assert!(
      message.contains("'get' on 'Headers'") && message.contains("1 argument required"),
      "{message}"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_receiver_that_is_not_headers_is_an_illegal_invocation() -> boa_engine::JsResult<()> {
    // Test: `undefined`, a number, a plain object, `Headers.prototype` and a `Response` are each refused.
    // Justification: the method lives on a shared prototype; a `Response` carries a `__headers` slot (the `Headers` it holds) of its
    // own, so the brand must be a property only a `Headers` has, or `Response` would pass for one.
    let mut world = crate::dom::test_world::world();
    for (label, receiver) in crate::host::test_receivers::not_a_headers(&mut world.context)? {
      let (kind, message) = crate::dom::test_world::refusal(
        super::headers_get(&receiver, &[string("x")], &mut world.context),
        &mut world.context,
      );
      std::assert_eq!(kind, "TypeError", "{label}");
      std::assert!(message.contains("Illegal invocation"), "{label}: {message}");
    }
    std::result::Result::Ok(())
  }
}

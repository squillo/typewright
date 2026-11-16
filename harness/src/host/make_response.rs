//! `make_response`: a `Response` for a scripted row: its `status`, its body text and the request URL.
//!
//! An ordinary object with `Response.prototype` and hidden state: `__status`, `__body`, `__url`, `__used` (false
//! until the body is read) and `__headers` (the same `Headers` object on every read, as `[SameObject]` requires).
//! The members are accessors and methods on the prototype (`install_fetch`), so nothing here is an own property a
//! script could overwrite. There are no redirects, so `url` is the request's URL WITHOUT its fragment (the Fetch standard excludes it from
//! `Response.url`; the request keeps it) and `redirected` is `false`.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(PRD-875-EXT P1): unit tests.
//! - 2026-11-15T15:20:00Z @AI(PRD-875-EXT D3): `make_response_of` takes the response's headers; `make_response` is the same with none.

/// A response with `status`, body `text` and request `url`.
pub fn make_response(
  status: u16,
  text: &str,
  url: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  make_response_of(
    status,
    text,
    &typewright::domain::vectors::host::response_headers::ResponseHeaders::empty(),
    url,
    context,
  )
}

/// A response with `status`, body `text`, headers `held` and request `url`.
pub fn make_response_of(
  status: u16,
  text: &str,
  held: &typewright::domain::vectors::host::response_headers::ResponseHeaders,
  url: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = crate::host::registry::entry("Response", context)?;
  let response = boa_engine::JsObject::with_object_proto(context.intrinsics());
  response.set_prototype(std::option::Option::Some(prototype));
  let headers = crate::host::make_headers::make_headers_of(held, context)?;
  let string = |value: &str| boa_engine::JsValue::from(boa_engine::JsString::from(value));
  crate::dom::hidden::set(
    &response,
    "__status",
    boa_engine::JsValue::from(u32::from(status)),
    context,
  )?;
  crate::dom::hidden::set(&response, "__body", string(text), context)?;
  crate::dom::hidden::set(&response, "__url", string(url), context)?;
  crate::dom::hidden::set(
    &response,
    "__used",
    boa_engine::JsValue::from(false),
    context,
  )?;
  crate::dom::hidden::set(
    &response,
    "__headers",
    boa_engine::JsValue::from(headers),
    context,
  )?;
  std::result::Result::Ok(response)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_response_is_a_response_whose_state_is_hidden_from_the_script() -> boa_engine::JsResult<()> {
    // Test: the object's prototype is `Response.prototype`, its five slots exist, and none of them is
    // enumerable.
    // Justification: `instanceof Response` and the brand checks depend on the prototype; a slot that showed up
    // in `Object.keys` or a `for..in` would leak the host's bookkeeping into the page's own data.
    let mut world = crate::dom::test_world::world();
    let response = super::make_response(201, "b", "https://example.test/x", &mut world.context)?;
    let prototype = crate::host::registry::entry("Response", &mut world.context)?;
    std::assert!(
      response
        .prototype()
        .is_some_and(|found| boa_engine::JsObject::equals(&found, &prototype))
    );
    for slot in ["__status", "__body", "__url", "__used", "__headers"] {
      std::assert!(
        response.has_own_property(boa_engine::JsString::from(slot), &mut world.context)?,
        "{slot}"
      );
    }
    std::assert_eq!(
      crate::dom::test_world::enumerable_keys(&response, &mut world.context)?,
      std::vec::Vec::<std::string::String>::new()
    );
    std::result::Result::Ok(())
  }
}

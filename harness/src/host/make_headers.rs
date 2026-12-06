//! `make_headers`: a new `Headers` object for a scripted response.
//!
//! The object holds the headers its row carries (`FetchRow::with_headers`) as pairs in the hidden `__pairs`
//! slot; a row scripted with none gives an object for which `get` answers `null` and `has` answers `false`,
//! which is true of the response that row describes. The hidden `__is_headers` slot is the brand
//! the methods check (not `__headers`, which a `Response` uses for the `Headers` it holds).
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): the brand slot is `__is_headers` (was `__headers`, which a `Response` also uses); unit tests.
//! - 2026-11-15T15:20:00Z @AI(typewright-v1 D3): `make_headers_of` holds a `ResponseHeaders` in the hidden `__pairs` slot; `make_headers` is the same with none.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A new `Headers` object holding no header.
pub fn make_headers(
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  make_headers_of(
    &typewright::domain::vectors::host::response_headers::ResponseHeaders::empty(),
    context,
  )
}

/// A new `Headers` object holding `held`. There is no separate empty case: no headers is `ResponseHeaders::empty()`.
pub fn make_headers_of(
  held: &typewright::domain::vectors::host::response_headers::ResponseHeaders,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = crate::host::registry::entry("Headers", context)?;
  let headers = boa_engine::JsObject::with_object_proto(context.intrinsics());
  headers.set_prototype(std::option::Option::Some(prototype));
  crate::bind::hidden::set(
    &headers,
    "__is_headers",
    boa_engine::JsValue::from(true),
    context,
  )?;
  let pairs = crate::host::header_pairs::to_value(held, context);
  crate::bind::hidden::set(&headers, "__pairs", pairs, context)?;
  std::result::Result::Ok(headers)
}

#[cfg(test)]
mod tests {
  #[test]
  fn headers_is_a_headers_with_its_own_brand_and_a_fresh_object_each_time()
  -> boa_engine::JsResult<()> {
    // Test: the prototype is `Headers.prototype`, the brand slot is true and hidden, and two calls give two
    // objects.
    // Justification: `instanceof Headers` depends on the prototype, the methods' brand check on the slot, and
    // two responses must never share a headers object.
    let mut world = crate::test_world::world();
    let first = super::make_headers(&mut world.context)?;
    let second = super::make_headers(&mut world.context)?;
    let prototype = crate::host::registry::entry("Headers", &mut world.context)?;
    std::assert!(
      first
        .prototype()
        .is_some_and(|found| boa_engine::JsObject::equals(&found, &prototype))
    );
    std::assert!(!boa_engine::JsObject::equals(&first, &second));
    std::assert!(
      crate::bind::hidden::get(&first, "__is_headers", &mut world.context)?.to_boolean()
    );
    std::assert_eq!(
      crate::test_world::enumerable_keys(&first, &mut world.context)?,
      std::vec::Vec::<std::string::String>::new()
    );
    std::result::Result::Ok(())
  }
}

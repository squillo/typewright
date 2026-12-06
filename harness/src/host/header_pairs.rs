//! `header_pairs`: a response's headers as a script value and back, the one place both directions live.
//!
//! The registry and a `Headers` object hold headers as an array of `[name, value]` arrays. `to_value` writes
//! that array from the core's `ResponseHeaders`; `from_value` reads it back THROUGH `ResponseHeaders::new`,
//! so the harness never restates a header rule: what the core refuses, this refuses.
//!
//! Revision History
//! - 2026-11-15T15:20:00Z @AI(typewright-v1 D3): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `headers` as an array of `[name, value]` arrays, in order.
pub fn to_value(
  headers: &typewright::domain::vectors::host::response_headers::ResponseHeaders,
  context: &mut boa_engine::Context,
) -> boa_engine::JsValue {
  let string = |text: &str| boa_engine::JsValue::from(boa_engine::JsString::from(text));
  let pairs: std::vec::Vec<boa_engine::JsValue> = headers
    .pairs()
    .iter()
    .map(|(name, value)| {
      boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
        [string(name), string(value)],
        context,
      ))
    })
    .collect();
  boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
    pairs, context,
  ))
}

/// The headers `value` holds: none when it is `undefined` (a row or an object written before headers
/// existed), else the pairs of the array, validated by the core.
pub fn from_value(
  value: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<typewright::domain::vectors::host::response_headers::ResponseHeaders> {
  if value.is_undefined() {
    return std::result::Result::Ok(
      typewright::domain::vectors::host::response_headers::ResponseHeaders::empty(),
    );
  }
  let malformed =
    || crate::host::type_error::type_error("response headers are not a list of pairs");
  let list =
    boa_engine::object::builtins::JsArray::from_object(value.as_object().ok_or_else(malformed)?)?;
  let mut pairs = std::vec::Vec::new();
  for index in 0..list.length(context)? {
    let pair = boa_engine::object::builtins::JsArray::from_object(
      list
        .get(index, context)?
        .as_object()
        .ok_or_else(malformed)?,
    )?;
    let name = pair
      .get(0, context)?
      .to_string(context)?
      .to_std_string_escaped();
    let text = pair
      .get(1, context)?
      .to_string(context)?
      .to_std_string_escaped();
    pairs.push((name, text));
  }
  let borrowed: std::vec::Vec<(&str, &str)> = pairs
    .iter()
    .map(|(name, text)| (name.as_str(), text.as_str()))
    .collect();
  typewright::domain::vectors::host::response_headers::ResponseHeaders::new(&borrowed)
    .map_err(|error| crate::host::type_error::type_error(&error.to_string()))
}

#[cfg(test)]
mod tests {
  #[test]
  fn headers_survive_the_round_trip_and_undefined_is_no_headers() -> boa_engine::JsResult<()> {
    // Test: two headers written by `to_value` come back equal from `from_value`; `undefined` reads as none.
    // Justification: the registry and every `Headers` object hold this shape; a lost or reordered pair
    // would change what a script reads.
    let mut world = crate::test_world::world();
    let headers = typewright::domain::vectors::host::response_headers::ResponseHeaders::new(&[
      ("X-Proof", "p"),
      ("Content-Length", "2"),
    ])
    .map_err(|error| crate::host::type_error::type_error(&error.to_string()))?;
    let value = super::to_value(&headers, &mut world.context);
    std::assert_eq!(super::from_value(&value, &mut world.context)?, headers);
    std::assert_eq!(
      super::from_value(&boa_engine::JsValue::undefined(), &mut world.context)?,
      typewright::domain::vectors::host::response_headers::ResponseHeaders::empty()
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_value_the_core_would_refuse_is_refused_here_too() {
    // Test: a list holding `Set-Cookie`, a non-list, and a list of non-pairs are each a `TypeError`.
    // Justification: a tampered registry must not smuggle in a header the core's constructor refuses.
    let mut world = crate::test_world::world();
    let string = |text: &str| boa_engine::JsValue::from(boa_engine::JsString::from(text));
    let pair = boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
      [string("Set-Cookie"), string("a=b")],
      &mut world.context,
    ));
    let forbidden = boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
      [pair],
      &mut world.context,
    ));
    let not_pairs = boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
      [string("x")],
      &mut world.context,
    ));
    for value in [forbidden, string("x"), not_pairs] {
      std::assert!(
        super::from_value(&value, &mut world.context).is_err(),
        "{value:?}"
      );
    }
  }
}

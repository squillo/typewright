//! `headers.get(name)`: the value of a response header, or `null`.
//!
//! Answers from the headers the response carries (`FetchRow::with_headers`), matched without case through the
//! core's `ResponseHeaders`; a response scripted with none answers `null` for every name. The argument
//! is required (a missing one is a `TypeError`) and the receiver must be a `Headers` object.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): the brand is the hidden `__is_headers` slot (a `Response` holds a `__headers` slot of its own and used to pass); unit tests.
//! - 2026-11-15T15:20:00Z @AI(typewright-v1 D3): answers from the headers the object holds, through the core's `ResponseHeaders`; a name that is not an HTTP token is a `TypeError` (DH-3).
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `Headers.prototype.get`.
pub fn headers_get(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let object = this
    .as_object()
    .filter(|object| {
      crate::bind::hidden::get(object, "__is_headers", context)
        .is_ok_and(|value| value.to_boolean())
    })
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  let asked =
    crate::host::required_string::required_string(arguments, 0, 1, "Headers", "get", context)?;
  // A name that is not an HTTP token is a `TypeError`, as in a browser (the owner's ruling DH-3, 2026-11-01).
  let name =
    typewright::domain::vectors::host::header_name::HeaderName::new(&asked).map_err(|_| {
      crate::host::type_error::type_error("Failed to execute 'get' on 'Headers': Invalid name")
    })?;
  let pairs = crate::bind::hidden::get(&object, "__pairs", context)?;
  let headers = crate::host::header_pairs::from_value(&pairs, context)?;
  std::result::Result::Ok(match headers.get(&name) {
    std::option::Option::Some(value) => {
      boa_engine::JsValue::from(boa_engine::JsString::from(value))
    }
    std::option::Option::None => boa_engine::JsValue::null(),
  })
}

#[cfg(test)]
mod tests {
  fn string(text: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(text))
  }

  #[test]
  fn a_name_that_is_not_a_token_is_a_type_error() -> boa_engine::JsResult<()> {
    // Test: the empty name and a name holding a space each throw a `TypeError` that names the method.
    // Justification: the owner's ruling DH-3 (2026-11-01) and his per-edit word of 2026-11-15: a browser throws
    // here, so answering as if the header were merely absent would be a false green. The empty name was an
    // element of `every_name_is_absent_from_an_empty_headers` until D3.
    let mut world = crate::test_world::world();
    let headers =
      boa_engine::JsValue::from(crate::host::make_headers::make_headers(&mut world.context)?);
    for argument in [string(""), string("a b")] {
      match super::headers_get(&headers, &[argument], &mut world.context) {
        std::result::Result::Err(error) => {
          let message = crate::describe_error::describe_error(&error, &mut world.context);
          std::assert!(message.contains("TypeError"), "{message}");
          std::assert!(
            message.contains("Failed to execute 'get' on 'Headers': Invalid name"),
            "{message}"
          );
        }
        std::result::Result::Ok(value) => std::panic!("expected a TypeError, got {value:?}"),
      }
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn a_header_the_response_carries_is_found_whatever_the_case() -> boa_engine::JsResult<()> {
    // Test: on a `Headers` holding `X-Proof: abc`, a lookup in another case finds it and another name does not.
    // Justification: D3's point: a scripted response carries headers, and a browser matches names without case.
    let mut world = crate::test_world::world();
    let held = typewright::domain::vectors::host::response_headers::ResponseHeaders::new(&[(
      "X-Proof", "abc",
    )])
    .map_err(|error| crate::host::type_error::type_error(&error.to_string()))?;
    let headers = boa_engine::JsValue::from(crate::host::make_headers::make_headers_of(
      &held,
      &mut world.context,
    )?);
    let value = super::headers_get(&headers, &[string("x-PROOF")], &mut world.context)?;
    std::assert_eq!(
      value.as_string().map(|text| text.to_std_string_escaped()),
      std::option::Option::Some(std::string::String::from("abc"))
    );
    let absent = super::headers_get(&headers, &[string("x-other")], &mut world.context)?;
    std::assert!(absent.is_null(), "{absent:?}");
    std::result::Result::Ok(())
  }

  #[test]
  fn every_name_is_absent_from_an_empty_headers() -> boa_engine::JsResult<()> {
    // Test: `get` answers `null` for a lower-case name, the same name capitalised and a
    // name that was never set; `undefined` is looked up as the name "undefined", not refused.
    // Justification: this `Headers` holds none, so `null` is the true answer for every name, and
    // a missing value is `null` (never `undefined`) in the standard: a seam's `=== null` check depends on it.
    let mut world = crate::test_world::world();
    let headers =
      boa_engine::JsValue::from(crate::host::make_headers::make_headers(&mut world.context)?);
    for argument in [
      string("content-type"),
      string("Content-Type"),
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
    let mut world = crate::test_world::world();
    let headers =
      boa_engine::JsValue::from(crate::host::make_headers::make_headers(&mut world.context)?);
    let (kind, message) = crate::test_world::refusal(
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
    let mut world = crate::test_world::world();
    for (label, receiver) in crate::host::test_receivers::not_a_headers(&mut world.context)? {
      let (kind, message) = crate::test_world::refusal(
        super::headers_get(&receiver, &[string("x")], &mut world.context),
        &mut world.context,
      );
      std::assert_eq!(kind, "TypeError", "{label}");
      std::assert!(message.contains("Illegal invocation"), "{label}: {message}");
    }
    std::result::Result::Ok(())
  }
}

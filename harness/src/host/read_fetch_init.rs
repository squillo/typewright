//! `read_fetch_init`: the `method` and `body` of a `fetch`'s second argument.
//!
//! The second argument is optional: missing, `undefined` and `null` all mean "no options". Anything else must be an
//! object (a string or a number is a `TypeError`, as in a browser). From the object this reads `method` (absent or
//! `undefined` is "none", otherwise converted to a string, not yet normalized) and `body` (absent, `undefined` and
//! `null` are "none"; otherwise the raw value, left for the caller to accept or refuse). `headers`,
//! `credentials`, `keepalive` and the other options are NOT read: a scripted row answers on method and URL
//! alone, so none of them can change the answer (a known limit, recorded in the host's documentation).
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `(method, body)` the script gave, each `None` when it gave none.
pub fn read_fetch_init(
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<(
  std::option::Option<std::string::String>,
  std::option::Option<boa_engine::JsValue>,
)> {
  let init = match arguments.get(1) {
    std::option::Option::None => {
      return std::result::Result::Ok((std::option::Option::None, std::option::Option::None));
    }
    std::option::Option::Some(value) if value.is_undefined() || value.is_null() => {
      return std::result::Result::Ok((std::option::Option::None, std::option::Option::None));
    }
    std::option::Option::Some(value) => value.as_object().ok_or_else(|| {
      crate::host::type_error::type_error(
        "Failed to execute 'fetch' on 'Window': parameter 2 is not of type 'RequestInit'.",
      )
    })?,
  };
  let method = init.get(boa_engine::JsString::from("method"), context)?;
  let method = if method.is_undefined() {
    std::option::Option::None
  } else {
    std::option::Option::Some(method.to_string(context)?.to_std_string_escaped())
  };
  let body = init.get(boa_engine::JsString::from("body"), context)?;
  let body = if body.is_undefined() || body.is_null() {
    std::option::Option::None
  } else {
    std::option::Option::Some(body)
  };
  std::result::Result::Ok((method, body))
}

#[cfg(test)]
mod tests {
  fn string(text: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(text))
  }

  /// An object with the given own properties.
  fn object(
    entries: &[(&str, boa_engine::JsValue)],
    context: &mut boa_engine::Context,
  ) -> boa_engine::JsValue {
    let mut initializer = boa_engine::object::ObjectInitializer::new(context);
    for (key, value) in entries {
      initializer.property(
        boa_engine::JsString::from(*key),
        value.clone(),
        boa_engine::property::Attribute::all(),
      );
    }
    boa_engine::JsValue::from(initializer.build())
  }

  fn read(
    arguments: &[boa_engine::JsValue],
    context: &mut boa_engine::Context,
  ) -> boa_engine::JsResult<(
    std::option::Option<std::string::String>,
    std::option::Option<boa_engine::JsValue>,
  )> {
    super::read_fetch_init(arguments, context)
  }

  #[test]
  fn no_init_or_an_empty_one_gives_neither_method_nor_body() -> boa_engine::JsResult<()> {
    // Test: no second argument, `undefined`, `null`, `{}` and `{ method: undefined }` each give (None, None).
    // Justification: every one of these is "the defaults" in the standard (a GET with no body); a reader that
    // saw `null` as an object, or `undefined` as the method "undefined", would turn a plain GET into a refusal.
    let mut world = crate::test_world::world();
    let url = string("/x");
    let empty = object(&[], &mut world.context);
    let undefined_method = object(
      &[("method", boa_engine::JsValue::undefined())],
      &mut world.context,
    );
    for arguments in [
      std::vec![url.clone()],
      std::vec![url.clone(), boa_engine::JsValue::undefined()],
      std::vec![url.clone(), boa_engine::JsValue::null()],
      std::vec![url.clone(), empty],
      std::vec![url.clone(), undefined_method],
    ] {
      let (method, body) = read(&arguments, &mut world.context)?;
      std::assert!(method.is_none() && body.is_none(), "{arguments:?}");
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn the_method_is_returned_as_written_and_the_body_as_the_script_gave_it()
  -> boa_engine::JsResult<()> {
    // Test: `{ method: 'post', body: '{"a":1}' }` gives ("post", that string): the method is NOT normalized
    // here; a numeric method is converted to its text; an empty-string body is still a body; a `null` or
    // `undefined` body is none; an object body is returned untouched for the caller to refuse.
    // Justification: normalizing belongs to `FetchMethod::from_request` (one place), and what is a valid body
    // is the caller's call; this reader must not lose the difference between "" and none, nor coerce an object
    // into `[object Object]` before the caller can see it is not a string.
    let mut world = crate::test_world::world();
    let url = string("/x");
    let post = object(
      &[("method", string("post")), ("body", string("{\"a\":1}"))],
      &mut world.context,
    );
    let (method, body) = read(&[url.clone(), post], &mut world.context)?;
    std::assert_eq!(
      method,
      std::option::Option::Some(std::string::String::from("post"))
    );
    std::assert_eq!(
      body.and_then(|body| body.as_string().map(|text| text.to_std_string_escaped())),
      std::option::Option::Some(std::string::String::from("{\"a\":1}"))
    );
    let numeric = object(
      &[("method", boa_engine::JsValue::from(5))],
      &mut world.context,
    );
    std::assert_eq!(
      read(&[url.clone(), numeric], &mut world.context)?.0,
      std::option::Option::Some(std::string::String::from("5"))
    );
    let empty_body = object(&[("body", string(""))], &mut world.context);
    std::assert!(
      read(&[url.clone(), empty_body], &mut world.context)?
        .1
        .is_some()
    );
    for none in [
      boa_engine::JsValue::null(),
      boa_engine::JsValue::undefined(),
    ] {
      let init = object(&[("body", none)], &mut world.context);
      std::assert!(read(&[url.clone(), init], &mut world.context)?.1.is_none());
    }
    let nested = object(&[], &mut world.context);
    let structured = object(&[("body", nested)], &mut world.context);
    std::assert!(
      read(&[url, structured], &mut world.context)?
        .1
        .is_some_and(|body| body.is_object())
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_init_that_is_not_an_object_is_a_type_error_naming_request_init() {
    // Test: a string and a number as the second argument each throw a `TypeError` naming `RequestInit`.
    // Justification: the standard converts the second argument to a dictionary and refuses a primitive; a
    // reader that ignored it would send a request the script did not mean (and drop its `method`).
    let mut world = crate::test_world::world();
    for init in [string("POST"), boa_engine::JsValue::from(1)] {
      let (kind, message) = crate::test_world::refusal(
        read(&[string("/x"), init], &mut world.context).map(|_| boa_engine::JsValue::undefined()),
        &mut world.context,
      );
      std::assert_eq!(kind, "TypeError");
      std::assert!(message.contains("RequestInit"), "{message}");
    }
  }
}

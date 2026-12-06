//! `response_getter`: the getter of the member at `index` of `RESPONSE_MEMBERS`.
//!
//! `ok` is true for a status in 200..=299; `status`, `url`, `bodyUsed` and `headers` read the hidden state;
//! `statusText` is `""`, `redirected` is `false` and `type` is `"basic"`. A receiver that is not a response (a
//! plain object, the prototype itself) is an "Illegal invocation" `TypeError`, the brand check the other
//! host objects have.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The getter for row `index` of `RESPONSE_MEMBERS`.
pub fn response_getter(index: usize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, _arguments, index: &usize, context| {
      let response = this
        .as_object()
        .filter(|object| {
          crate::bind::hidden::get(object, "__status", context).is_ok_and(|value| value.is_number())
        })
        .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
      let string = |value: &str| boa_engine::JsValue::from(boa_engine::JsString::from(value));
      let status = crate::bind::hidden::get(&response, "__status", context)?.to_u32(context)?;
      std::result::Result::Ok(
        match crate::host::response_members::RESPONSE_MEMBERS[*index] {
          "ok" => boa_engine::JsValue::from((200..=299).contains(&status)),
          "status" => boa_engine::JsValue::from(status),
          "statusText" => string(""),
          "url" => crate::bind::hidden::get(&response, "__url", context)?,
          "redirected" => boa_engine::JsValue::from(false),
          "type" => string("basic"),
          "bodyUsed" => crate::bind::hidden::get(&response, "__used", context)?,
          _ => crate::bind::hidden::get(&response, "__headers", context)?,
        },
      )
    },
    index,
  )
}

#[cfg(test)]
mod tests {
  const URL: &str = "https://example.test/x";

  fn index_of(name: &str) -> usize {
    crate::host::response_members::RESPONSE_MEMBERS
      .iter()
      .position(|member| *member == name)
      .unwrap_or_else(|| std::panic!("`{name}` is not a Response member"))
  }

  fn read(
    response: &boa_engine::JsObject,
    name: &str,
    context: &mut boa_engine::Context,
  ) -> boa_engine::JsResult<boa_engine::JsValue> {
    super::response_getter(index_of(name)).call(
      &boa_engine::JsValue::from(response.clone()),
      &[],
      context,
    )
  }

  fn text(value: &boa_engine::JsValue) -> std::option::Option<std::string::String> {
    value.as_string().map(|text| text.to_std_string_escaped())
  }

  #[test]
  fn ok_is_true_exactly_for_a_status_in_200_to_299() -> boa_engine::JsResult<()> {
    // Test: `ok` is false at 199 and 300, true at 200 and 299, false at 404.
    // Justification: the shipped seams branch on `.ok` for every call; a boundary off by one in either
    // direction would make a 300 look like a success or a 299 like a failure.
    for (status, expected) in [
      (199, false),
      (200, true),
      (299, true),
      (300, false),
      (404, false),
    ] {
      let mut world = crate::test_world::world();
      let response =
        crate::host::make_response::make_response(status, "", URL, &mut world.context)?;
      let value = read(&response, "ok", &mut world.context)?;
      std::assert_eq!(
        value.as_boolean(),
        std::option::Option::Some(expected),
        "{status}"
      );
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn status_url_and_body_used_read_back_what_the_response_was_built_with()
  -> boa_engine::JsResult<()> {
    // Test: a 404 response for `https://example.test/x` reads back status 404, that URL, and `bodyUsed`
    // false; once the hidden `__used` slot is true, `bodyUsed` reads true.
    // Justification: each member must read its OWN slot; two getters reading each other's slot would pass a
    // test that only checks one response.
    let mut world = crate::test_world::world();
    let response = crate::host::make_response::make_response(404, "b", URL, &mut world.context)?;
    std::assert_eq!(
      read(&response, "status", &mut world.context)?.as_number(),
      std::option::Option::Some(404.0)
    );
    std::assert_eq!(
      text(&read(&response, "url", &mut world.context)?),
      std::option::Option::Some(std::string::String::from(URL))
    );
    std::assert_eq!(
      read(&response, "bodyUsed", &mut world.context)?.as_boolean(),
      std::option::Option::Some(false)
    );
    crate::bind::hidden::set(
      &response,
      "__used",
      boa_engine::JsValue::from(true),
      &mut world.context,
    )?;
    std::assert_eq!(
      read(&response, "bodyUsed", &mut world.context)?.as_boolean(),
      std::option::Option::Some(true)
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn the_fixed_members_answer_what_a_scripted_response_always_is() -> boa_engine::JsResult<()> {
    // Test: `statusText` is `""`, `redirected` is false and `type` is `"basic"`.
    // Justification: a scripted row has no status text, never redirects and is same-origin by construction;
    // these are the true answers, and a getter that fell through to the headers arm would return an object.
    let mut world = crate::test_world::world();
    let response = crate::host::make_response::make_response(200, "", URL, &mut world.context)?;
    std::assert_eq!(
      text(&read(&response, "statusText", &mut world.context)?),
      std::option::Option::Some(std::string::String::new())
    );
    std::assert_eq!(
      read(&response, "redirected", &mut world.context)?.as_boolean(),
      std::option::Option::Some(false)
    );
    std::assert_eq!(
      text(&read(&response, "type", &mut world.context)?),
      std::option::Option::Some(std::string::String::from("basic"))
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn headers_is_one_headers_object_per_response_and_each_response_has_its_own()
  -> boa_engine::JsResult<()> {
    // Test: reading `headers` twice gives the same object, whose prototype is `Headers.prototype`; a second
    // response has a different one.
    // Justification: `headers` is `[SameObject]`, so a seam may stash it and compare; sharing one object
    // across responses would let a header set on one appear on another once headers are modelled.
    let mut world = crate::test_world::world();
    let first = crate::host::make_response::make_response(200, "", URL, &mut world.context)?;
    let second = crate::host::make_response::make_response(200, "", URL, &mut world.context)?;
    let object = |value: boa_engine::JsValue| {
      value
        .as_object()
        .unwrap_or_else(|| std::panic!("headers is not an object"))
    };
    let a = object(read(&first, "headers", &mut world.context)?);
    let b = object(read(&first, "headers", &mut world.context)?);
    let other = object(read(&second, "headers", &mut world.context)?);
    std::assert!(boa_engine::JsObject::equals(&a, &b));
    std::assert!(!boa_engine::JsObject::equals(&a, &other));
    let headers_prototype = crate::host::registry::entry("Headers", &mut world.context)?;
    std::assert!(
      a.prototype()
        .is_some_and(|prototype| boa_engine::JsObject::equals(&prototype, &headers_prototype))
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_receiver_that_is_not_a_response_is_an_illegal_invocation_for_every_member()
  -> boa_engine::JsResult<()> {
    // Test: each of the eight getters, called on `undefined`, a number, a plain object, `Response.prototype`
    // and a `Headers`, throws a `TypeError` "Illegal invocation".
    // Justification: the getters live on a shared prototype, so a script can borrow one; without the brand
    // check the call would read a hidden slot the receiver does not have and answer `undefined`, passing a
    // `Headers` off as a response.
    let mut world = crate::test_world::world();
    let receivers = crate::host::test_receivers::not_a_response(&mut world.context)?;
    for name in crate::host::response_members::RESPONSE_MEMBERS {
      for (label, receiver) in &receivers {
        let (kind, message) = crate::test_world::refusal(
          super::response_getter(index_of(name)).call(receiver, &[], &mut world.context),
          &mut world.context,
        );
        std::assert_eq!(kind, "TypeError", "{name} on {label}");
        std::assert!(
          message.contains("Illegal invocation"),
          "{name} on {label}: {message}"
        );
      }
    }
    std::result::Result::Ok(())
  }
}

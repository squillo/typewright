//! `install_fetch`: the global `fetch`, the `Response` and `Headers` interfaces, and the scripted rows they answer from.
//!
//! The rows (`[method, url, status, body]`) and the base URL (the document's location) are stored in the registry,
//! where the natives read them: a native is a plain function with no captured state. The interfaces are the DOM
//! host's `install_interface`, registered in the HOST registry like `Location`, so `instanceof Response` is genuine;
//! their constructors throw, because nothing builds a `Response` or `Headers` itself yet (no seam does).
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-06T02:51:51Z @AI(typewright-v1 D0): data contracts. The host member names this file installs or reports are the library's `host_member` consts, not string literals.
//! - 2026-11-15T15:20:00Z @AI(typewright-v1 D3): each row's headers are stored as pairs in a second registry list, `fetch_row_headers`, in the rows' order; the row list keeps its four cells, so the test that pins it is unchanged.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs fetch from `fixture`'s rows and location.
pub fn install_fetch(
  fixture: &typewright::domain::vectors::host::host_fixture::HostFixture,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let registry = crate::host::registry::object(context)?;
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("fetch_base"),
    boa_engine::JsValue::from(boa_engine::JsString::from(fixture.env.location.href())),
    context,
  )?;
  let rows: std::vec::Vec<boa_engine::JsValue> = fixture
    .fetch
    .rows
    .iter()
    .map(|row| {
      boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
        [
          boa_engine::JsValue::from(boa_engine::JsString::from(row.method().as_str())),
          boa_engine::JsValue::from(boa_engine::JsString::from(row.url())),
          boa_engine::JsValue::from(u32::from(row.status())),
          boa_engine::JsValue::from(boa_engine::JsString::from(row.body())),
        ],
        context,
      ))
    })
    .collect();
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("fetch_rows"),
    boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
      rows, context,
    )),
    context,
  )?;
  // Each row's headers, in the rows' order, in their own registry list: the row list keeps its four cells.
  let held: std::vec::Vec<boa_engine::JsValue> = fixture
    .fetch
    .rows
    .iter()
    .map(|row| crate::host::header_pairs::to_value(row.headers(), context))
    .collect();
  registry.create_data_property_or_throw(
    boa_engine::JsString::from("fetch_row_headers"),
    boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
      held, context,
    )),
    context,
  )?;
  let response = crate::bind::install_interface::install_interface(
    "Response",
    std::option::Option::None,
    &registry,
    context,
  )?;
  let headers = crate::bind::install_interface::install_interface(
    "Headers",
    std::option::Option::None,
    &registry,
    context,
  )?;
  crate::bind::define_method::define_method(
    &response,
    "json",
    crate::host::response_json::response_json,
    0,
    context,
  )?;
  crate::bind::define_method::define_method(
    &response,
    "text",
    crate::host::response_text::response_text,
    0,
    context,
  )?;
  crate::bind::define_method::define_method(
    &headers,
    "get",
    crate::host::headers_get::headers_get,
    1,
    context,
  )?;
  crate::bind::define_method::define_method(
    &headers,
    "has",
    crate::host::headers_has::headers_has,
    1,
    context,
  )?;
  for (index, name) in crate::host::response_members::RESPONSE_MEMBERS
    .iter()
    .enumerate()
  {
    crate::bind::define_accessor::define_accessor(
      &response,
      name,
      crate::host::response_getter::response_getter(index),
      std::option::Option::None,
      context,
    )?;
  }
  context.register_global_builtin_callable(
    boa_engine::JsString::from(typewright::domain::ts_module::host_member::FETCH),
    1,
    boa_engine::NativeFunction::from_fn_ptr(crate::host::fetch::fetch),
  )?;
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  type Method = typewright::domain::vectors::host::fetch_method::FetchMethod;

  #[test]
  fn the_fixtures_rows_and_location_are_stored_for_the_natives_to_read() {
    // Test: the registry holds the document's location as `fetch_base` and one `[method, url, status, body]`
    // row per scripted row, in order.
    // Justification: `resolve_fetch_url` and `fetch_answer` read exactly these; a row stored in another
    // order, or with its fields shuffled, would be answered differently from what the vector scripted.
    let mut world = crate::test_world::world_serving(std::vec![
      crate::test_world::row(Method::Get, "https://example.test/a", 200, "one"),
      crate::test_world::row(Method::Post, "https://example.test/b", 201, ""),
    ]);
    std::assert_eq!(
      crate::test_world::registry_rows("fetch_rows", &mut world.context),
      std::vec![
        std::vec!["GET", "https://example.test/a", "200", "one"],
        std::vec!["POST", "https://example.test/b", "201", ""],
      ]
    );
    let base = crate::host::registry::object(&mut world.context)
      .and_then(|registry| {
        registry.get(boa_engine::JsString::from("fetch_base"), &mut world.context)
      })
      .and_then(|value| value.to_string(&mut world.context))
      .map(|text| text.to_std_string_escaped());
    std::assert_eq!(
      base.ok(),
      std::option::Option::Some(std::string::String::from("https://example.test/"))
    );
  }

  #[test]
  fn the_global_and_the_two_interfaces_are_bound_and_the_members_are_read_only()
  -> boa_engine::JsResult<()> {
    // Test: `fetch` is a global function of one declared argument; `Response.prototype` has `json` and `text`
    // and `Headers.prototype` has `get` and `has`; every `Response` member is a getter with no setter.
    // Justification: these are the surfaces the shipped seams use; a member that was a plain writable
    // property would let a script overwrite `status` and make a later assertion pass for the wrong reason.
    let mut world = crate::test_world::world();
    let global = world.context.global_object();
    let fetch = global.get(boa_engine::JsString::from("fetch"), &mut world.context)?;
    std::assert!(fetch.as_callable().is_some());
    let length = fetch
      .as_object()
      .map(|function| function.get(boa_engine::JsString::from("length"), &mut world.context))
      .transpose()?;
    std::assert_eq!(
      length.and_then(|length| length.as_number()),
      std::option::Option::Some(1.0)
    );
    for (interface, methods) in [("Response", ["json", "text"]), ("Headers", ["get", "has"])] {
      let prototype = crate::host::registry::entry(interface, &mut world.context)?;
      for method in methods {
        let found = prototype.get(boa_engine::JsString::from(method), &mut world.context)?;
        std::assert!(found.as_callable().is_some(), "{interface}.{method}");
      }
    }
    let response = crate::host::registry::entry("Response", &mut world.context)?;
    for name in crate::host::response_members::RESPONSE_MEMBERS {
      let descriptor = crate::test_world::descriptor(&response, name, &mut world.context)?
        .unwrap_or_else(|| std::panic!("Response.prototype has no `{name}`"));
      let getter = descriptor.get(boa_engine::JsString::from("get"), &mut world.context)?;
      let setter = descriptor.get(boa_engine::JsString::from("set"), &mut world.context)?;
      std::assert!(getter.as_callable().is_some(), "{name} has a getter");
      std::assert!(setter.is_undefined(), "{name} has no setter");
    }
    std::result::Result::Ok(())
  }
}

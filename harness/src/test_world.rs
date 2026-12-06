//! `test_world`: a context with the DOM and host installed and one attached `div`, for unit tests of natives.
//!
//! A native is a plain function of `(this, arguments, context)`, so its refusals and its handling of values
//! the model cannot express (a `null`, a position that is not one of the four, a receiver that is not an
//! element) are tested by calling it directly, with no script involved. Compiled for tests only.
//!
//! Revision History
//! - 2026-10-24T21:40:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): `install_host` takes the fixture (it installs fetch).
//! - 2026-10-24T23:55:00Z @AI(typewright-v1 P1): `world_with(fixture)`, for natives that read the seeded host
//!   (`fetch_answer`); `world()` is `world_with` of an empty host.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): `world_at(href)`, `describe`, and for natives that return a
//!   promise: `promise_state`, `rejection`, `fulfilled`; `registry_rows` reads the host's effect and refusal
//!   lists as text; `row`, `world_serving(rows)` and `push_registry_row`; `enumerable_keys` and `descriptor`
//!   (through the engine's own `Object` statics) for what a script can see of an object's properties.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types): `enforcing_world()`, a world whose document enforces Trusted Types; `identity_rule`, `policy_with` and `trusted_html` make a policy and mint through it, as the printed prelude does.
//! - 2026-11-20T14:03:28Z @AI(typewright-v1 TW-10 E4, the per-environment world): moved here from `dom/`, since the DOM's tests and the host's both run in it; it is the page's world, built by `install_world` (it installed the DOM and the host itself).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A context and the attached `div` its natives are called on.
pub(crate) struct World {
  /// The context, with the DOM and the host installed.
  pub context: boa_engine::Context,
  /// A `div` appended to the body.
  pub element: boa_engine::JsObject,
}

/// A fresh world, with an empty host at `https://example.test/`.
pub(crate) fn world() -> World {
  world_at("https://example.test/")
}

/// A fresh world, with an empty host whose document is at `href`.
pub(crate) fn world_at(href: &str) -> World {
  let location = match typewright::domain::vectors::host::host_location::HostLocation::new(href) {
    std::result::Result::Ok(location) => location,
    std::result::Result::Err(error) => std::panic!("test world location: {error:?}"),
  };
  world_with(typewright::domain::vectors::host::host_fixture::HostFixture::empty(location))
}

/// A fresh world at `https://example.test/` whose document enforces Trusted Types.
pub(crate) fn enforcing_world() -> World {
  let location = match typewright::domain::vectors::host::host_location::HostLocation::new(
    "https://example.test/",
  ) {
    std::result::Result::Ok(location) => location,
    std::result::Result::Err(error) => std::panic!("test world location: {error:?}"),
  };
  world_with(
    typewright::domain::vectors::host::host_fixture::HostFixture::empty(location)
      .with_trusted_types(
        typewright::domain::vectors::host::trusted_types_host::TrustedTypesHost::Enforcing,
      ),
  )
}

/// A native function that returns its first argument: the rule the printed prelude's policy has.
pub(crate) fn identity_rule(context: &mut boa_engine::Context) -> boa_engine::JsValue {
  fn identity(
    _this: &boa_engine::JsValue,
    arguments: &[boa_engine::JsValue],
    _context: &mut boa_engine::Context,
  ) -> boa_engine::JsResult<boa_engine::JsValue> {
    std::result::Result::Ok(
      arguments
        .first()
        .cloned()
        .unwrap_or_else(boa_engine::JsValue::undefined),
    )
  }
  boa_engine::JsValue::from(
    boa_engine::object::FunctionObjectBuilder::new(
      context.realm(),
      boa_engine::NativeFunction::from_fn_ptr(identity),
    )
    .length(1)
    .build(),
  )
}

/// `trustedTypes.createPolicy('typewright', { createHTML: rule })` in an enforcing world; `undefined` gives no options.
pub(crate) fn policy_with(
  rule: boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let factory = context
    .global_object()
    .get(boa_engine::JsString::from("trustedTypes"), context)?;
  let name = boa_engine::JsValue::from(boa_engine::JsString::from(
    typewright::domain::vectors::host::trusted_types_host::TrustedTypesHost::POLICY,
  ));
  if rule.is_undefined() {
    return crate::host::create_policy::create_policy(&factory, &[name], context);
  }
  let options = boa_engine::JsObject::with_object_proto(context.intrinsics());
  options.create_data_property_or_throw(boa_engine::JsString::from("createHTML"), rule, context)?;
  crate::host::create_policy::create_policy(
    &factory,
    &[name, boa_engine::JsValue::from(options)],
    context,
  )
}

/// A `TrustedHTML` of `markup`, minted as the printed prelude mints one: through a policy whose rule is the identity.
pub(crate) fn trusted_html(
  markup: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let rule = identity_rule(context);
  let policy = policy_with(rule, context)?;
  crate::host::policy_create_html::policy_create_html(
    &policy,
    &[boa_engine::JsValue::from(boa_engine::JsString::from(
      markup,
    ))],
    context,
  )
}

/// A fresh world whose host is seeded from `fixture` (scripted fetch rows, a location, stored state).
pub(crate) fn world_with(
  fixture: typewright::domain::vectors::host::host_fixture::HostFixture,
) -> World {
  let mut context = boa_engine::Context::default();
  let described = |error: boa_engine::JsError| std::panic!("test world: {error:?}");
  if let std::result::Result::Err(error) = crate::install_world::install_world(
    typewright::domain::environment::target_environment::Environment::Page,
    &fixture,
    &mut context,
  ) {
    described(error);
  }
  let element = match crate::dom::make_element::make_element("div", &mut context) {
    std::result::Result::Ok(element) => element,
    std::result::Result::Err(error) => std::panic!("test world element: {error:?}"),
  };
  let body = match crate::dom::protos::entry("document", &mut context).and_then(|document| {
    document
      .get(boa_engine::JsString::from("body"), &mut context)
      .map(|value| value.as_object())
  }) {
    std::result::Result::Ok(std::option::Option::Some(body)) => body,
    other => std::panic!("test world body: {other:?}"),
  };
  if let std::result::Result::Err(error) = crate::dom::append_child::append_child(
    &boa_engine::JsValue::from(body),
    &[boa_engine::JsValue::from(element.clone())],
    &mut context,
  ) {
    described(error);
  }
  World { context, element }
}

/// The `(name, message)` of the error object `value` (`TypeError`, `SyntaxError`, ...).
pub(crate) fn describe(
  value: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> (std::string::String, std::string::String) {
  let object = match value.as_object() {
    std::option::Option::Some(object) => object,
    std::option::Option::None => std::panic!("the error is not an object: {value:?}"),
  };
  let read = |key: &str, context: &mut boa_engine::Context| {
    object
      .get(boa_engine::JsString::from(key), context)
      .and_then(|value| value.to_string(context))
      .map(|text| text.to_std_string_escaped())
      .unwrap_or_default()
  };
  (read("name", context), read("message", context))
}

/// The message of a refused call, and its error name (`TypeError`, `SyntaxError`, ...).
pub(crate) fn refusal(
  result: boa_engine::JsResult<boa_engine::JsValue>,
  context: &mut boa_engine::Context,
) -> (std::string::String, std::string::String) {
  match result {
    std::result::Result::Ok(value) => std::panic!("expected a refusal, got {value:?}"),
    std::result::Result::Err(error) => match error.into_opaque(context) {
      std::result::Result::Ok(value) => describe(&value, context),
      std::result::Result::Err(error) => std::panic!("the refusal is not a value: {error:?}"),
    },
  }
}

/// The state of the promise a native returned; the native itself must not have failed.
pub(crate) fn promise_state(
  result: boa_engine::JsResult<boa_engine::JsValue>,
) -> boa_engine::builtins::promise::PromiseState {
  let promise = match result {
    std::result::Result::Ok(value) => value
      .as_object()
      .map(boa_engine::object::builtins::JsPromise::from_object),
    std::result::Result::Err(error) => {
      std::panic!("the native threw instead of returning a promise: {error:?}")
    }
  };
  match promise {
    std::option::Option::Some(std::result::Result::Ok(promise)) => promise.state(),
    other => std::panic!("the native did not return a promise: {other:?}"),
  }
}

/// The `(name, message)` a returned promise was rejected with.
pub(crate) fn rejection(
  result: boa_engine::JsResult<boa_engine::JsValue>,
  context: &mut boa_engine::Context,
) -> (std::string::String, std::string::String) {
  match promise_state(result) {
    boa_engine::builtins::promise::PromiseState::Rejected(reason) => describe(&reason, context),
    other => std::panic!("expected a rejected promise, got {other:?}"),
  }
}

/// The value a returned promise was fulfilled with.
pub(crate) fn fulfilled(result: boa_engine::JsResult<boa_engine::JsValue>) -> boa_engine::JsValue {
  match promise_state(result) {
    boa_engine::builtins::promise::PromiseState::Fulfilled(value) => value,
    other => std::panic!("expected a fulfilled promise, got {other:?}"),
  }
}

/// The rows of the host registry's list `name` (`effects`, `refusals`), each as its cells' text.
pub(crate) fn registry_rows(
  name: &str,
  context: &mut boa_engine::Context,
) -> std::vec::Vec<std::vec::Vec<std::string::String>> {
  let text = |value: boa_engine::JsValue, context: &mut boa_engine::Context| {
    value
      .to_string(context)
      .map(|text| text.to_std_string_escaped())
      .unwrap_or_else(|error| std::panic!("test world cell: {error:?}"))
  };
  let list = match crate::host::registry::entry(name, context)
    .and_then(boa_engine::object::builtins::JsArray::from_object)
  {
    std::result::Result::Ok(list) => list,
    std::result::Result::Err(error) => std::panic!("test world list `{name}`: {error:?}"),
  };
  let length = list.length(context).unwrap_or_default();
  let mut rows = std::vec::Vec::new();
  for index in 0..length {
    let row = match list
      .get(index, context)
      .and_then(|value| {
        value
          .as_object()
          .ok_or_else(|| crate::host::type_error::type_error("a row is not an array"))
      })
      .and_then(boa_engine::object::builtins::JsArray::from_object)
    {
      std::result::Result::Ok(row) => row,
      std::result::Result::Err(error) => std::panic!("test world row {index}: {error:?}"),
    };
    let width = row.length(context).unwrap_or_default();
    let mut cells = std::vec::Vec::new();
    for at in 0..width {
      let cell = row.get(at, context).unwrap_or_default();
      cells.push(text(cell, context));
    }
    rows.push(cells);
  }
  rows
}

/// A scripted fetch row; a row the core refuses is a defect of the test.
pub(crate) fn row(
  method: typewright::domain::vectors::host::fetch_method::FetchMethod,
  url: &str,
  status: u16,
  body: &str,
) -> typewright::domain::vectors::host::fetch_row::FetchRow {
  match typewright::domain::vectors::host::fetch_row::FetchRow::new(method, url, status, body) {
    std::result::Result::Ok(row) => row,
    std::result::Result::Err(error) => std::panic!("test world row: {error:?}"),
  }
}

/// A fresh world at `https://example.test/` whose fetch script is `rows`.
pub(crate) fn world_serving(
  rows: std::vec::Vec<typewright::domain::vectors::host::fetch_row::FetchRow>,
) -> World {
  let location = match typewright::domain::vectors::host::host_location::HostLocation::new(
    "https://example.test/",
  ) {
    std::result::Result::Ok(location) => location,
    std::result::Result::Err(error) => std::panic!("test world location: {error:?}"),
  };
  let mut fixture = typewright::domain::vectors::host::host_fixture::HostFixture::empty(location);
  fixture.fetch.rows = rows;
  world_with(fixture)
}

/// Appends a row of `cells` to the host registry's list `name`, as the host's own recorders do.
pub(crate) fn push_registry_row(name: &str, cells: &[&str], context: &mut boa_engine::Context) {
  let pushed = crate::host::registry::entry(name, context)
    .and_then(boa_engine::object::builtins::JsArray::from_object)
    .and_then(|list| {
      let row = boa_engine::object::builtins::JsArray::from_iter(
        cells
          .iter()
          .map(|cell| boa_engine::JsValue::from(boa_engine::JsString::from(*cell))),
        context,
      );
      list.push(row, context).map(|_| ())
    });
  if let std::result::Result::Err(error) = pushed {
    std::panic!("test world push to `{name}`: {error:?}");
  }
}

/// The engine's own `Object.<function>(arguments...)`, so a test sees what a script would.
fn object_static(
  function: &str,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let constructor = context.intrinsics().constructors().object().constructor();
  let function = constructor.get(boa_engine::JsString::from(function), context)?;
  match function.as_callable() {
    std::option::Option::Some(callable) => {
      callable.call(&boa_engine::JsValue::from(constructor), arguments, context)
    }
    std::option::Option::None => std::panic!("the engine's `Object.{function:?}` is not callable"),
  }
}

/// The names `Object.keys(object)` lists: the own ENUMERABLE string keys a `for..in` or `Object.keys` shows.
pub(crate) fn enumerable_keys(
  object: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<std::string::String>> {
  let keys = object_static(
    "keys",
    &[boa_engine::JsValue::from(object.clone())],
    context,
  )?;
  let list = match keys.as_object() {
    std::option::Option::Some(list) => boa_engine::object::builtins::JsArray::from_object(list)?,
    std::option::Option::None => std::panic!("`Object.keys` did not return an array"),
  };
  let length = list.length(context)?;
  let mut names = std::vec::Vec::new();
  for index in 0..length {
    names.push(
      list
        .get(index, context)?
        .to_string(context)?
        .to_std_string_escaped(),
    );
  }
  std::result::Result::Ok(names)
}

/// `Object.getOwnPropertyDescriptor(object, key)`: the descriptor object, or `None` when `object` has no such own key.
pub(crate) fn descriptor(
  object: &boa_engine::JsObject,
  key: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::option::Option<boa_engine::JsObject>> {
  let found = object_static(
    "getOwnPropertyDescriptor",
    &[
      boa_engine::JsValue::from(object.clone()),
      boa_engine::JsValue::from(boa_engine::JsString::from(key)),
    ],
    context,
  )?;
  std::result::Result::Ok(found.as_object())
}

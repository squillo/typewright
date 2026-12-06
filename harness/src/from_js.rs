//! `from_js`: a Boa value as the core's `ReadValue`, STRICTLY.
//!
//! JSON-shaped values only: `null`, booleans, strings, finite numbers, arrays of such, and plain objects
//! (own enumerable string keys, `Object.prototype` or no prototype) of such. A top-level `undefined` is
//! `ReadValue::Undefined` (the commonest wrong answer a script gives, so it is its own variant). Anything
//! else is REFUSED with its reason, never coerced:
//!
//! - a function, a symbol, a bigint;
//! - `NaN`, `Infinity`: `JSON.stringify` would silently print `null`, which hides a wrong answer;
//! - a nested `undefined` (`{a: undefined}`, `[undefined]`): `JSON.stringify` would omit or null it; read the
//!   member's own path instead, which answers `Undefined` exactly;
//! - a Date, a Map, a Set, a class instance (a non-plain object), a lone-surrogate string, a cycle.
//! - a value nested deeper than `MAX_DEPTH` levels: the walk is bounded by that limit, never by the process stack, so a
//!   pathological value (a self-holding one, should the cycle check be absent, or a hostile deep one) is an ANSWER, not
//!   a stack overflow that aborts the whole test process and names no failing test.
//!
//! A number that is integral and within 2^53 becomes a JSON integer (`1.0` reads as `1`, `-0` as `0`),
//! because JavaScript has one number type and `serde_json` distinguishes `1` from `1.0`.
//!
//! Revision History
//! - 2026-10-23T15:01:24Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-02T03:08:17Z @AI(typewright-v1 P11 step A1 closure, found by the Rust runner's bootstrap run): `MAX_DEPTH`; a value nested deeper is refused as "nested deeper than 64 levels". The Rust runner judged H06 (the cycle check removed) CRASHED, not killed: the walk recursed until the stack overflowed and the process aborted, so no test could fail by name.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The largest integer a double holds exactly.
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_992.0;

/// The deepest nesting of arrays and plain objects the reader walks. A value nested deeper is REFUSED, so the
/// recursion is bounded by this limit and not by the process stack.
const MAX_DEPTH: usize = 64;

/// `value` as a `ReadValue`, or why it cannot be read.
pub fn from_js(
  value: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> std::result::Result<typewright::domain::vectors::read_value::ReadValue, std::string::String> {
  if value.is_undefined() {
    return std::result::Result::Ok(typewright::domain::vectors::read_value::ReadValue::Undefined);
  }
  let mut stack = std::vec::Vec::new();
  json_of(value, &mut stack, context).map(typewright::domain::vectors::read_value::ReadValue::Json)
}

/// The JSON `value` names; `stack` holds the objects being walked, to refuse a cycle.
fn json_of(
  value: &boa_engine::JsValue,
  stack: &mut std::vec::Vec<boa_engine::JsObject>,
  context: &mut boa_engine::Context,
) -> std::result::Result<serde_json::Value, std::string::String> {
  if value.is_undefined() {
    return std::result::Result::Err(std::string::String::from(
      "a nested undefined (read the member's own path to see it)",
    ));
  }
  if value.is_null() {
    return std::result::Result::Ok(serde_json::Value::Null);
  }
  if let std::option::Option::Some(flag) = value.as_boolean() {
    return std::result::Result::Ok(serde_json::Value::Bool(flag));
  }
  if let std::option::Option::Some(number) = value.as_number() {
    return number_json(number);
  }
  if let std::option::Option::Some(text) = value.as_string() {
    return text
      .to_std_string()
      .map(serde_json::Value::String)
      .map_err(|_| std::string::String::from("a string with a lone surrogate"));
  }
  if value.is_bigint() {
    return std::result::Result::Err(std::string::String::from("a bigint"));
  }
  if value.is_symbol() {
    return std::result::Result::Err(std::string::String::from("a symbol"));
  }
  match value.as_object() {
    std::option::Option::Some(object) => object_json(&object, stack, context),
    std::option::Option::None => {
      std::result::Result::Err(std::string::String::from("an unknown value kind"))
    }
  }
}

/// A finite number as a JSON number; an integral one within 2^53 as an integer.
fn number_json(number: f64) -> std::result::Result<serde_json::Value, std::string::String> {
  if !number.is_finite() {
    return std::result::Result::Err(std::format!("the non-finite number {number}"));
  }
  if number.fract() == 0.0 && number.abs() <= MAX_SAFE_INTEGER {
    return std::result::Result::Ok(serde_json::Value::from(number as i64));
  }
  serde_json::Number::from_f64(number)
    .map(serde_json::Value::Number)
    .ok_or_else(|| std::string::String::from("a number JSON cannot hold"))
}

/// An array or a plain object as JSON.
fn object_json(
  object: &boa_engine::JsObject,
  stack: &mut std::vec::Vec<boa_engine::JsObject>,
  context: &mut boa_engine::Context,
) -> std::result::Result<serde_json::Value, std::string::String> {
  if object.is_callable() {
    return std::result::Result::Err(std::string::String::from("a function"));
  }
  if stack.contains(object) {
    return std::result::Result::Err(std::string::String::from("a cycle"));
  }
  if stack.len() >= MAX_DEPTH {
    return std::result::Result::Err(std::format!("nested deeper than {MAX_DEPTH} levels"));
  }
  stack.push(object.clone());
  let json = if object.is_array() {
    array_json(object, stack, context)
  } else {
    plain_object_json(object, stack, context)
  };
  stack.pop();
  json
}

/// An array's elements, in order.
fn array_json(
  array: &boa_engine::JsObject,
  stack: &mut std::vec::Vec<boa_engine::JsObject>,
  context: &mut boa_engine::Context,
) -> std::result::Result<serde_json::Value, std::string::String> {
  let length = boa_engine::object::builtins::JsArray::from_object(array.clone())
    .and_then(|wrapped| wrapped.length(context))
    .map_err(|error| crate::describe_error::describe_error(&error, context))?;
  let mut items = std::vec::Vec::new();
  for index in 0..length {
    let element = array
      .get(index, context)
      .map_err(|error| crate::describe_error::describe_error(&error, context))?;
    items.push(json_of(&element, stack, context)?);
  }
  std::result::Result::Ok(serde_json::Value::Array(items))
}

/// A plain object's own enumerable string-keyed members.
fn plain_object_json(
  object: &boa_engine::JsObject,
  stack: &mut std::vec::Vec<boa_engine::JsObject>,
  context: &mut boa_engine::Context,
) -> std::result::Result<serde_json::Value, std::string::String> {
  let object_prototype = context.intrinsics().constructors().object().prototype();
  match object.prototype() {
    std::option::Option::None => {}
    std::option::Option::Some(prototype) if prototype == object_prototype => {}
    std::option::Option::Some(_) => {
      return std::result::Result::Err(std::string::String::from(
        "a non-plain object (a Date, Map, Set or class instance)",
      ));
    }
  }
  let constructor = context.intrinsics().constructors().object().constructor();
  let symbols = static_call(&constructor, "getOwnPropertySymbols", object, context)?;
  if symbols_present(&symbols, context)? {
    return std::result::Result::Err(std::string::String::from("a symbol key"));
  }
  let names = static_call(&constructor, "keys", object, context)?;
  let length = boa_engine::object::builtins::JsArray::from_object(names.clone())
    .and_then(|wrapped| wrapped.length(context))
    .map_err(|error| crate::describe_error::describe_error(&error, context))?;
  let mut members = serde_json::Map::new();
  for position in 0..length {
    let name = names
      .get(position, context)
      .map_err(|error| crate::describe_error::describe_error(&error, context))?
      .to_string(context)
      .map_err(|error| crate::describe_error::describe_error(&error, context))?;
    let text = name
      .to_std_string()
      .map_err(|_| std::string::String::from("a key with a lone surrogate"))?;
    let member = object
      .get(name, context)
      .map_err(|error| crate::describe_error::describe_error(&error, context))?;
    members.insert(text, json_of(&member, stack, context)?);
  }
  std::result::Result::Ok(serde_json::Value::Object(members))
}

/// `Object.<name>(target)`, as the engine's own spec'd builtin answers it: the array it returns. The
/// engine's enumerable-own-keys rule is used instead of a second one written here.
fn static_call(
  constructor: &boa_engine::JsObject,
  name: &str,
  target: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> std::result::Result<boa_engine::JsObject, std::string::String> {
  let describe = |error: boa_engine::JsError, context: &mut boa_engine::Context| {
    crate::describe_error::describe_error(&error, context)
  };
  let function = constructor
    .get(boa_engine::JsString::from(name), context)
    .map_err(|error| describe(error, context))?
    .as_object()
    .filter(|candidate| candidate.is_callable())
    .ok_or_else(|| std::format!("Object.{name} is not callable"))?;
  function
    .call(
      &boa_engine::JsValue::from(constructor.clone()),
      &[boa_engine::JsValue::from(target.clone())],
      context,
    )
    .map_err(|error| describe(error, context))?
    .as_object()
    .ok_or_else(|| std::format!("Object.{name} did not return an array"))
}

/// Whether the array `symbols` (from `getOwnPropertySymbols`) holds anything.
fn symbols_present(
  symbols: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> std::result::Result<bool, std::string::String> {
  boa_engine::object::builtins::JsArray::from_object(symbols.clone())
    .and_then(|wrapped| wrapped.length(context))
    .map(|length| length > 0)
    .map_err(|error| crate::describe_error::describe_error(&error, context))
}

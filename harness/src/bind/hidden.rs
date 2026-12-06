//! `hidden`: a node's internal state, kept in NON-ENUMERABLE own properties.
//!
//! A node is an ordinary Boa object with a real prototype chain; what the host needs to remember (tag,
//! attributes, children, listeners) lives in properties whose names start `__`, defined non-enumerable
//! so `Object.keys` and the strict reader never see them. They are the host's own data properties,
//! never accessors, so a read cannot run script.
//!
//! Revision History
//! - 2026-10-23T15:36:36Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): moved here from `dom/` unchanged, into `crate::bind`: the DOM and the host state both bind with it, so the host binds into a world with no DOM without naming the DOM's module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The hidden property `key` of `object`.
pub fn get(
  object: &boa_engine::JsObject,
  key: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  object.get(boa_engine::JsString::from(key), context)
}

/// Defines the hidden property `key` of `object` as `value` (writable, non-enumerable).
pub fn set(
  object: &boa_engine::JsObject,
  key: &str,
  value: boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  object
    .define_property_or_throw(
      boa_engine::JsString::from(key),
      boa_engine::property::PropertyDescriptor::builder()
        .value(value)
        .writable(true)
        .enumerable(false)
        .configurable(true),
      context,
    )
    .map(|_| ())
}

/// The hidden property `key` of `object` as a string, or `None` when it is absent or not a string.
pub fn get_string(
  object: &boa_engine::JsObject,
  key: &str,
  context: &mut boa_engine::Context,
) -> std::option::Option<std::string::String> {
  get(object, key, context)
    .ok()
    .and_then(|value| value.as_string())
    .and_then(|text| text.to_std_string().ok())
}

/// The hidden property `key` of `object` as an object, or `None`.
pub fn get_object(
  object: &boa_engine::JsObject,
  key: &str,
  context: &mut boa_engine::Context,
) -> std::option::Option<boa_engine::JsObject> {
  get(object, key, context)
    .ok()
    .and_then(|value| value.as_object())
}

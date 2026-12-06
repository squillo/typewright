//! `live_list_has`: the `has` trap of a live `NodeList`.
//!
//! `index in list` is true exactly when an item is at that index NOW, which `forEach` asks before it reads each one,
//! and `'length' in list` is true; every other key is asked of the proxy's target and its prototype chain.
//!
//! Revision History
//! - 2026-12-01T18:25:29Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `has` trap: `(target, key)`.
pub fn live_list_has(
  _handler: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let target = arguments
    .first()
    .and_then(boa_engine::JsValue::as_object)
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  let key = arguments
    .get(1)
    .cloned()
    .unwrap_or_default()
    .to_property_key(context)?;
  if let boa_engine::property::PropertyKey::Index(index) = &key {
    let items = crate::dom::live_list_items::live_list_items(&target, context)?;
    return std::result::Result::Ok(boa_engine::JsValue::from(
      (index.get() as usize) < items.len(),
    ));
  }
  if key == boa_engine::property::PropertyKey::from(boa_engine::JsString::from("length")) {
    return std::result::Result::Ok(boa_engine::JsValue::from(true));
  }
  target
    .has_property(key, context)
    .map(boa_engine::JsValue::from)
}

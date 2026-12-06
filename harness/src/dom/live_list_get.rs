//! `live_list_get`: the `get` trap of a live `NodeList`.
//!
//! An index reads the item at that index NOW (`live_list_items`), or `undefined` past the end; `length` reads how
//! many there are now. Every other key is read from the proxy's target, whose prototype is `NodeList.prototype`, so
//! `item`, `forEach`, `entries`, `keys`, `values` and `Symbol.iterator` are the static list's, and they read the
//! items and the length through this trap. `for…of` over the list is `Array.prototype.values` reading it, so a loop
//! sees an element named after it started, as a browser's does.
//!
//! Revision History
//! - 2026-12-01T18:25:29Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `get` trap: `(target, key, receiver)`.
pub fn live_list_get(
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
    return std::result::Result::Ok(
      items
        .get(index.get() as usize)
        .cloned()
        .map(boa_engine::JsValue::from)
        .unwrap_or_default(),
    );
  }
  if key == boa_engine::property::PropertyKey::from(boa_engine::JsString::from("length")) {
    let items = crate::dom::live_list_items::live_list_items(&target, context)?;
    return std::result::Result::Ok(boa_engine::JsValue::from(items.len() as u32));
  }
  target.get(key, context)
}

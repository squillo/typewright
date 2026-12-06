//! `storage_guard`: the proxy trap that refuses a named property on a storage object.
//!
//! In a browser `localStorage.x = 1` is `setItem('x', '1')`, and `localStorage.x` reads it back. This host
//! binds the method API only, so an assignment would otherwise create an ordinary property that is never
//! stored, never counted and never reported in the outcome: a script would appear to work and a vector would
//! assert on a state that does not include it. The trap makes it a `TypeError` instead. It guards `set` and
//! `defineProperty` (so `Object.defineProperty(localStorage, ...)` is no way round it).
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `set` / `defineProperty` trap: always a `TypeError` naming the property.
pub fn storage_guard(
  _handler: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let property = arguments
    .get(1)
    .and_then(|key| key.to_string(context).ok())
    .map(|text| text.to_std_string_escaped())
    .unwrap_or_else(|| std::string::String::from("a symbol"));
  std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
    "Storage named properties are not bound by this host: `{property}` (use setItem and getItem)"
  )))
}

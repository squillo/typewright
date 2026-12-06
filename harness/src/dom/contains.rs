//! `node.contains(other)`: whether `other` is the node itself or one of its descendants.
//!
//! `contains(null)` is `false`, as in a browser.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `contains`.
pub fn contains(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let node = crate::bind::this_object::this_object(this, "contains")?;
  let mut current = arguments.first().and_then(|value| value.as_object());
  while let std::option::Option::Some(candidate) = current {
    if candidate == node {
      return std::result::Result::Ok(boa_engine::JsValue::from(true));
    }
    current = crate::bind::hidden::get_object(&candidate, "__parent", context);
  }
  std::result::Result::Ok(boa_engine::JsValue::from(false))
}

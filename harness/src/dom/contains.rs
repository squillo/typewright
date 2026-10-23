//! `node.contains(other)`: whether `other` is the node itself or one of its descendants.
//!
//! `contains(null)` is `false`, as in a browser.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(PRD-875-EXT P1): NEW.

/// The native `contains`.
pub fn contains(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let node = crate::dom::this_object::this_object(this, "contains")?;
  let mut current = arguments.first().and_then(|value| value.as_object());
  while let std::option::Option::Some(candidate) = current {
    if candidate == node {
      return std::result::Result::Ok(boa_engine::JsValue::from(true));
    }
    current = crate::dom::hidden::get_object(&candidate, "__parent", context);
  }
  std::result::Result::Ok(boa_engine::JsValue::from(false))
}

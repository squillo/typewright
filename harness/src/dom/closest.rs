//! `element.closest(selector)`: the element itself or its nearest ancestor that matches; else `null`.
//!
//! Unlike the descendant combinator, `closest` includes the element ITSELF as the first candidate.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(PRD-875-EXT P1): NEW.

/// The native `closest`.
pub fn closest(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::dom::this_object::this_object(this, "closest")?;
  let selector = crate::dom::parse_selector::parse_selector(arguments, context)?;
  let mut current = std::option::Option::Some(crate::dom::boa_node::BoaNode(element));
  while let std::option::Option::Some(node) = current {
    if crate::selector_matches::matches(&selector, &node, context) {
      return std::result::Result::Ok(boa_engine::JsValue::from(node.0));
    }
    current = crate::node_view::NodeView::parent(&node, context);
  }
  std::result::Result::Ok(boa_engine::JsValue::null())
}

//! `children_of`: a node's child NODES (elements and text), in order.
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T22:00:00Z @AI(PRD-875-EXT P1): returns every child node, text included (it said "child elements" when only elements could be children).
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.

/// The children of `node` (empty when it has none or is not a node).
pub fn children_of(
  node: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<boa_engine::JsObject>> {
  let array = match crate::bind::hidden::get_object(node, "__children", context) {
    std::option::Option::Some(array) => array,
    std::option::Option::None => return std::result::Result::Ok(std::vec::Vec::new()),
  };
  let array = boa_engine::object::builtins::JsArray::from_object(array)?;
  let length = array.length(context)?;
  let mut children = std::vec::Vec::new();
  for position in 0..length {
    if let std::option::Option::Some(child) = array.get(position, context)?.as_object() {
      children.push(child);
    }
  }
  std::result::Result::Ok(children)
}

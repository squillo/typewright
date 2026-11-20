//! `is_attached`: whether a node's parent chain reaches the document.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.

/// Whether `node` is the document or below it.
pub fn is_attached(
  node: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<bool> {
  let document = crate::dom::protos::entry("document", context)?;
  let mut cursor = std::option::Option::Some(node.clone());
  while let std::option::Option::Some(current) = cursor {
    if current == document {
      return std::result::Result::Ok(true);
    }
    cursor = crate::bind::hidden::get_object(&current, "__parent", context);
  }
  std::result::Result::Ok(false)
}

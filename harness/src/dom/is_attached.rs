//! `is_attached`: whether a node's parent chain reaches the document.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

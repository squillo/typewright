//! `node.parentNode`: the parent, or `null`.
//!
//! An accessor on `Node.prototype` that reads the hidden parent, so it is always what the tree says (it used to
//! be a data property written by `appendChild`, which a second tree operation could have left stale). The
//! document is the parent of the root element and has none itself (`null`, where it used to read `undefined`).
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native getter of `Node.prototype.parentNode`.
pub fn get_parent_node(
  this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (node, _) = crate::dom::node_receiver::node_receiver(this, context)?;
  std::result::Result::Ok(
    crate::bind::hidden::get_object(&node, "__parent", context)
      .map_or_else(boa_engine::JsValue::null, boa_engine::JsValue::from),
  )
}

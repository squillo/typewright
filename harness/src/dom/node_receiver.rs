//! `node_receiver`: `this` as a node of this host and its kind, or an "Illegal invocation" `TypeError`.
//!
//! The accessors of `Node.prototype` are shared by every node, so a call with some other receiver (a plain
//! object, the prototype itself, the window) is refused, the same brand check the storage and location
//! objects have.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The node `this` and its kind.
pub fn node_receiver(
  this: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<(boa_engine::JsObject, crate::dom::node_kind::NodeKind)> {
  let object = this
    .as_object()
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  let kind = crate::dom::node_kind::node_kind(&object, context)
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  std::result::Result::Ok((object, kind))
}

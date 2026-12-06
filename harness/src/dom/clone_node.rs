//! `node.cloneNode(deep)`: a detached copy; with `deep` true, of everything below it as well.
//!
//! `deep` is an optional boolean: missing or `undefined` is false, so `cloneNode()` copies the node alone. The
//! copy has no parent. The document cannot be cloned here and is refused. The copy itself is `clone_tree`.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `cloneNode`.
pub fn clone_node(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (node, _) = crate::dom::node_receiver::node_receiver(this, context)?;
  let deep = arguments.first().is_some_and(|value| value.to_boolean());
  crate::dom::clone_tree::clone_tree(&node, deep, context).map(boa_engine::JsValue::from)
}

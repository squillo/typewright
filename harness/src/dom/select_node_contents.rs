//! `range.selectNodeContents(node)`: the range now starts at offset 0 of `node`.
//!
//! The argument must be a node of this host (a browser's `TypeError` otherwise). The DOM standard refuses a doctype
//! here (`InvalidNodeTypeError`); the host has none. The end (offset `node`'s length) is not kept: see `make_range`.
//!
//! Revision History
//! - 2026-12-01T20:39:22Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): NEW.
//! - 2026-12-03T23:23:59Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Restore a known zero start offset on reselection.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `selectNodeContents`.
pub fn select_node_contents(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let (state, _) = crate::dom::range_receiver::range_receiver(this, context)?;
  let node = crate::dom::node_argument::node_argument(arguments, 0, "selectNodeContents", context)?;
  crate::bind::hidden::set(&state, "__start", boa_engine::JsValue::from(node), context)?;
  crate::bind::hidden::set(&state, "__retargeted", false.into(), context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}

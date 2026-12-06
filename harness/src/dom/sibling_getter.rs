//! `sibling_getter`: the getter of `nextSibling` (`delta` 1) or `previousSibling` (`delta` -1).
//!
//! The neighbouring child node of the same parent, text included, or `null` at either end or with no parent.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The getter for the sibling `delta` places along.
pub fn sibling_getter(delta: isize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, _arguments, delta: &isize, context| {
      let (node, _) = crate::dom::node_receiver::node_receiver(this, context)?;
      let found = crate::dom::sibling_of::sibling_of(&node, *delta, context)?;
      std::result::Result::Ok(
        found.map_or_else(boa_engine::JsValue::null, boa_engine::JsValue::from),
      )
    },
    delta,
  )
}

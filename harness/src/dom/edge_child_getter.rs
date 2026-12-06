//! `edge_child_getter`: the getter of `firstChild` (`last` false) or `lastChild` (`last` true).
//!
//! The first or last of ALL child nodes, text included, or `null` when there are none. This is what makes the
//! shipped clear-loop `while (el.firstChild) el.removeChild(el.firstChild)` empty an element whose content was
//! set with `textContent`.
//!
//! Revision History
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The getter for `firstChild` or, with `last`, `lastChild`.
pub fn edge_child_getter(last: bool) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, _arguments, last: &bool, context| {
      let (node, _) = crate::dom::node_receiver::node_receiver(this, context)?;
      let children = crate::dom::children_of::children_of(&node, context)?;
      let found = if *last {
        children.last()
      } else {
        children.first()
      };
      std::result::Result::Ok(
        found
          .cloned()
          .map_or_else(boa_engine::JsValue::null, boa_engine::JsValue::from),
      )
    },
    last,
  )
}

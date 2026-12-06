//! `listeners_of`: a node's registered listeners, in registration order.
//!
//! A SNAPSHOT: a listener added while an event is being dispatched does not run for that dispatch,
//! as in a browser.
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The listeners of `node` (empty when it has none or is not an event target).
pub fn listeners_of(
  node: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<crate::dom::listener::Listener>> {
  let stored = match crate::bind::hidden::get_object(node, "__listeners", context) {
    std::option::Option::Some(stored) => stored,
    std::option::Option::None => return std::result::Result::Ok(std::vec::Vec::new()),
  };
  let stored = boa_engine::object::builtins::JsArray::from_object(stored)?;
  let length = stored.length(context)?;
  let mut listeners = std::vec::Vec::new();
  for position in 0..length {
    let triple = match stored.get(position, context)?.as_object() {
      std::option::Option::Some(triple) => triple,
      std::option::Option::None => continue,
    };
    let event_type = triple
      .get(0, context)?
      .to_string(context)?
      .to_std_string_escaped();
    let capture = triple.get(2, context)?.to_boolean();
    if let std::option::Option::Some(function) = triple.get(1, context)?.as_object() {
      listeners.push(crate::dom::listener::Listener {
        event_type,
        function,
        capture,
      });
    }
  }
  std::result::Result::Ok(listeners)
}

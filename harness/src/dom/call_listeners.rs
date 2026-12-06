//! `call_listeners`: run one node's matching listeners for one phase, in the browser's order.
//!
//! Capture: capturing listeners only. Bubble: non-capturing only. At the target: capturing first, then
//! the rest, each group in registration order. The list is a snapshot taken before the first call. A
//! listener that throws STOPS the dispatch and fails the session (a browser would report it and carry on;
//! a harness that carried on could pass a script that broke).
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Runs the listeners of `node` for `event_type` in `phase`.
pub fn call_listeners(
  node: &boa_engine::JsObject,
  event: &boa_engine::JsObject,
  event_type: &str,
  phase: crate::dom::phase::Phase,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let matching: std::vec::Vec<crate::dom::listener::Listener> =
    crate::dom::listeners_of::listeners_of(node, context)?
      .into_iter()
      .filter(|listener| listener.event_type == event_type)
      .collect();
  let ordered: std::vec::Vec<crate::dom::listener::Listener> = match phase {
    crate::dom::phase::Phase::Capture => matching
      .into_iter()
      .filter(|listener| listener.capture)
      .collect(),
    crate::dom::phase::Phase::Bubble => matching
      .into_iter()
      .filter(|listener| !listener.capture)
      .collect(),
    crate::dom::phase::Phase::AtTarget => {
      let (capturing, rest): (std::vec::Vec<_>, std::vec::Vec<_>) =
        matching.into_iter().partition(|listener| listener.capture);
      capturing.into_iter().chain(rest).collect()
    }
  };
  if ordered.is_empty() {
    return std::result::Result::Ok(());
  }
  event.set(
    boa_engine::JsString::from("currentTarget"),
    boa_engine::JsValue::from(node.clone()),
    true,
    context,
  )?;
  event.set(
    boa_engine::JsString::from("eventPhase"),
    boa_engine::JsValue::from(phase.number()),
    true,
    context,
  )?;
  for listener in ordered {
    listener.function.call(
      &boa_engine::JsValue::from(node.clone()),
      &[boa_engine::JsValue::from(event.clone())],
      context,
    )?;
  }
  std::result::Result::Ok(())
}

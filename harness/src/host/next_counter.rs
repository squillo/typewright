//! `next_counter`: the next value of a counter kept in the host registry, starting at 1.
//!
//! The timer ids and the timer creation order are each a counter in the registry (`next_timer_id`,
//! `next_timer_seq`), so they live in the engine heap like everything else the host keeps.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Takes the next value of the counter `name`: 1 the first time, then 2, 3, ...
pub fn next_counter(name: &str, context: &mut boa_engine::Context) -> boa_engine::JsResult<u64> {
  let registry = crate::host::registry::object(context)?;
  let current = registry
    .get(boa_engine::JsString::from(name), context)?
    .to_number(context)?;
  let next = if current.is_finite() && current >= 0.0 {
    current as u64 + 1
  } else {
    1
  };
  registry.set(
    boa_engine::JsString::from(name),
    boa_engine::JsValue::from(next as f64),
    true,
    context,
  )?;
  std::result::Result::Ok(next)
}

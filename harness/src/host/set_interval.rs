//! `setInterval(callback, delay, ...args)`: run `callback` every `delay` ms of virtual time (at least 1).
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `setInterval`.
pub fn set_interval(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  crate::host::create_timer::create_timer("setInterval", arguments, true, context)
}

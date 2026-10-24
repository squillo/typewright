//! `setInterval(callback, delay, ...args)`: run `callback` every `delay` ms of virtual time (at least 1).
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The native `setInterval`.
pub fn set_interval(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  crate::host::create_timer::create_timer("setInterval", arguments, true, context)
}

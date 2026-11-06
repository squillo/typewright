//! `setTimeout(callback, delay, ...args)`: run `callback` once, `delay` ms of virtual time from now.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-06T02:51:51Z @AI(PRD-875-EXT D0): data contracts. The host member names this file installs or reports are the library's `host_member` consts, not string literals.

/// The native `setTimeout`.
pub fn set_timeout(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  crate::host::create_timer::create_timer(
    typewright::domain::ts_module::host_member::SET_TIMEOUT,
    arguments,
    false,
    context,
  )
}

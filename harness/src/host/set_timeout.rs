//! `setTimeout(callback, delay, ...args)`: run `callback` once, `delay` ms of virtual time from now.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-06T02:51:51Z @AI(typewright-v1 D0): data contracts. The host member names this file installs or reports are the library's `host_member` consts, not string literals.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

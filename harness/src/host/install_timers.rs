//! `install_timers`: the global `setTimeout`, `setInterval`, `clearTimeout` and `clearInterval`.
//!
//! The functions are plain natives over the table in the registry (`read_timers`, `write_timers`). Nothing
//! runs a timer on its own: virtual time moves only when a vector says so (`Kickoff::AdvanceTime`, run by
//! `advance_time`), so a timer that is never advanced to never fires, as it would not in a page that is
//! closed first.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-06T02:51:51Z @AI(typewright-v1 D0): data contracts. The host member names this file installs or reports are the library's `host_member` consts, not string literals.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs the four timer globals.
pub fn install_timers(context: &mut boa_engine::Context) -> boa_engine::JsResult<()> {
  context.register_global_builtin_callable(
    boa_engine::JsString::from(typewright::domain::ts_module::host_member::SET_TIMEOUT),
    2,
    boa_engine::NativeFunction::from_fn_ptr(crate::host::set_timeout::set_timeout),
  )?;
  context.register_global_builtin_callable(
    boa_engine::JsString::from("setInterval"),
    2,
    boa_engine::NativeFunction::from_fn_ptr(crate::host::set_interval::set_interval),
  )?;
  context.register_global_builtin_callable(
    boa_engine::JsString::from(typewright::domain::ts_module::host_member::CLEAR_TIMEOUT),
    1,
    boa_engine::NativeFunction::from_fn_ptr(crate::host::clear_timer::clear_timer),
  )?;
  context.register_global_builtin_callable(
    boa_engine::JsString::from("clearInterval"),
    1,
    boa_engine::NativeFunction::from_fn_ptr(crate::host::clear_timer::clear_timer),
  )?;
  std::result::Result::Ok(())
}

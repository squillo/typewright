//! `install_timers`: the global `setTimeout`, `setInterval`, `clearTimeout` and `clearInterval`.
//!
//! The functions are plain natives over the table in the registry (`read_timers`, `write_timers`). Nothing
//! runs a timer on its own: virtual time moves only when a vector says so (`Kickoff::AdvanceTime`, run by
//! `advance_time`), so a timer that is never advanced to never fires, as it would not in a page that is
//! closed first.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(PRD-875-EXT P1): NEW.

/// Installs the four timer globals.
pub fn install_timers(context: &mut boa_engine::Context) -> boa_engine::JsResult<()> {
  context.register_global_builtin_callable(
    boa_engine::JsString::from("setTimeout"),
    2,
    boa_engine::NativeFunction::from_fn_ptr(crate::host::set_timeout::set_timeout),
  )?;
  context.register_global_builtin_callable(
    boa_engine::JsString::from("setInterval"),
    2,
    boa_engine::NativeFunction::from_fn_ptr(crate::host::set_interval::set_interval),
  )?;
  context.register_global_builtin_callable(
    boa_engine::JsString::from("clearTimeout"),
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

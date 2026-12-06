//! `clearTimeout(id)` and `clearInterval(id)`: cancel the timer with that id, if it is pending.
//!
//! The two are one function, as in the standard: they share one id space, so either clears either kind. An
//! id that is not pending (already fired, already cleared, never issued, `undefined`) does nothing.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `clearTimeout` / `clearInterval`.
pub fn clear_timer(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let id = match arguments.first() {
    std::option::Option::Some(value) => value.to_i32(context)?,
    std::option::Option::None => 0,
  };
  let mut timers = crate::host::read_timers::read_timers(context)?;
  timers.retain(|timer| i64::from(timer.id) != i64::from(id));
  crate::host::write_timers::write_timers(&timers, context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}

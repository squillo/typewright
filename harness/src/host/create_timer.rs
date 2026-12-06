//! `create_timer`: the shared body of `setTimeout` and `setInterval`.
//!
//! The callback must be a FUNCTION. A string would be evaluated as script, a code sink the harness does not
//! bind (the language law, ch15 §526: no script text is evaluated to drive a run), so it is refused with a
//! message instead of being coerced. The delay converts as WebIDL's `long` does (`ToInt32`, so `NaN` is 0 and
//! 2^31 wraps negative) and a negative delay is 0; an INTERVAL's period is at least 1 ms, because a period
//! of 0 never lets virtual time advance (its FIRST run is still due after `delay`, so a delay of 0 runs at
//! once and then every millisecond). Further arguments are kept and passed to the callback. The timer
//! falls due at the clock's current time plus the delay, and the call returns its id: 1, 2, 3, ..., one
//! sequence shared by timeouts and intervals.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Creates a timer for `name` (`setTimeout` or `setInterval`) from `arguments`; `repeat` makes an interval.
pub fn create_timer(
  name: &str,
  arguments: &[boa_engine::JsValue],
  repeat: bool,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let callback = arguments
    .first()
    .and_then(|value| value.as_object())
    .filter(|object| object.is_callable())
    .ok_or_else(|| {
      crate::host::type_error::type_error(&std::format!(
        "{name}: the callback must be a function (a string would be evaluated as script, which this host does not bind)"
      ))
    })?;
  let delay = match arguments.get(1) {
    std::option::Option::Some(value) => value.to_i32(context)?.max(0) as u64,
    std::option::Option::None => 0,
  };
  let now = context.clock().system_time_millis().max(0) as u64;
  let id = crate::host::next_counter::next_counter("next_timer_id", context)? as u32;
  let seq = crate::host::next_counter::next_counter("next_timer_seq", context)?;
  let mut timers = crate::host::read_timers::read_timers(context)?;
  timers.push(crate::host::timer::Timer {
    id,
    due: now + delay,
    period: if repeat {
      std::option::Option::Some(delay.max(1))
    } else {
      std::option::Option::None
    },
    seq,
    callback,
    args: arguments.iter().skip(2).cloned().collect(),
  });
  crate::host::write_timers::write_timers(&timers, context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(id))
}

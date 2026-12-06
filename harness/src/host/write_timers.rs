//! `write_timers`: replace the pending timers with `timers`, in that order.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T05:40:00Z @AI(typewright-v1 P1): a timeout is written as period 0 (it was -1), see `read_timers`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Makes `timers` the registry's table.
pub fn write_timers(
  timers: &[crate::host::timer::Timer],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let table = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "timers", context,
  )?)?;
  while table.length(context)? > 0 {
    table.pop(context)?;
  }
  for timer in timers {
    let args =
      boa_engine::object::builtins::JsArray::from_iter(timer.args.iter().cloned(), context);
    let row = boa_engine::object::builtins::JsArray::from_iter(
      [
        boa_engine::JsValue::from(timer.id),
        boa_engine::JsValue::from(timer.due as f64),
        boa_engine::JsValue::from(timer.period.map_or(0.0, |period| period as f64)),
        boa_engine::JsValue::from(timer.seq as f64),
        boa_engine::JsValue::from(timer.callback.clone()),
        boa_engine::JsValue::from(args),
      ],
      context,
    );
    table.push(row, context)?;
  }
  std::result::Result::Ok(())
}

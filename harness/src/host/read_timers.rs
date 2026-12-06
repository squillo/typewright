//! `read_timers`: the pending timers, in the order they sit in the table.
//!
//! A row is `[id, due, period, seq, callback, args]`, with `period` `0` for a timeout: a real interval period is
//! never below 1 (`create_timer` clamps it), so `0` is free to mean "none".
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T05:40:00Z @AI(typewright-v1 P1): a timeout is `period` 0, not -1 (mutant M25 showed the old test `< 0.0`
//!   could not be told from `< 1.0`, because no row ever held a period in between).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The timers in the registry's table.
pub fn read_timers(
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<crate::host::timer::Timer>> {
  let table = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "timers", context,
  )?)?;
  let length = table.length(context)?;
  let mut timers = std::vec::Vec::new();
  for index in 0..length {
    let row = boa_engine::object::builtins::JsArray::from_object(
      table
        .get(index, context)?
        .as_object()
        .ok_or_else(|| crate::host::type_error::type_error("a timer row is not an array"))?,
    )?;
    let number = |at: u64, context: &mut boa_engine::Context| -> boa_engine::JsResult<f64> {
      row.get(at, context)?.to_number(context)
    };
    let period = number(2, context)?;
    let args = boa_engine::object::builtins::JsArray::from_object(
      row
        .get(5, context)?
        .as_object()
        .ok_or_else(|| crate::host::type_error::type_error("a timer has no argument list"))?,
    )?;
    let mut collected = std::vec::Vec::new();
    for at in 0..args.length(context)? {
      collected.push(args.get(at, context)?);
    }
    timers.push(crate::host::timer::Timer {
      id: number(0, context)? as u32,
      due: number(1, context)? as u64,
      period: if period < 1.0 {
        std::option::Option::None
      } else {
        std::option::Option::Some(period as u64)
      },
      seq: number(3, context)? as u64,
      callback: row
        .get(4, context)?
        .as_object()
        .ok_or_else(|| crate::host::type_error::type_error("a timer has no callback"))?,
      args: collected,
    });
  }
  std::result::Result::Ok(timers)
}

//! `advance_time`: move virtual time forward by `millis` and run the timers that fall due.
//!
//! The target is the clock's time now plus `millis`. Repeatedly: take the next timer due by the target
//! (`next_due`), move the clock to its due time, reschedule it (an interval, one period on, with a fresh
//! creation order) or remove it (a timeout), call its callback with the arguments it was created with, then
//! DRAIN THE PROMISE JOBS it queued, so a microtask runs between two timers as it does between two tasks. A
//! timer a callback creates runs in the same span if it falls due within it. When nothing more is due the
//! clock moves to the target. The table is written BEFORE the callback runs, so a callback that clears its
//! own interval removes the row that was just rescheduled.
//!
//! A callback that throws fails the session at `stage`. More than `TIMER_FIRING_LIMIT` callbacks in one span
//! fail it too: an interval over a long span is otherwise an unbounded loop in virtual time.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Advances `clock` by `millis`, running the timers that fall due; failures are reported at `stage`.
pub fn advance_time(
  context: &mut boa_engine::Context,
  clock: &boa_engine::context::time::FixedClock,
  stage: &str,
  millis: u64,
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  let described = |error: boa_engine::JsError, context: &mut boa_engine::Context| {
    crate::harness_error::HarnessError::ScriptFailed {
      stage: std::string::String::from(stage),
      message: crate::describe_error::describe_error(&error, context),
    }
  };
  let now = |clock: &boa_engine::context::time::FixedClock| {
    boa_engine::context::time::Clock::system_time_millis(clock).max(0) as u64
  };
  let target = now(clock).saturating_add(millis);
  let mut fired = 0_usize;
  loop {
    let mut timers =
      crate::host::read_timers::read_timers(context).map_err(|error| described(error, context))?;
    let keys: std::vec::Vec<(u64, u64)> =
      timers.iter().map(|timer| (timer.due, timer.seq)).collect();
    let Some(index) = crate::host::next_due::next_due(&keys, target) else {
      let current = now(clock);
      if current < target {
        clock.forward(target - current);
      }
      return std::result::Result::Ok(());
    };
    fired += 1;
    if fired > crate::limits::TIMER_FIRING_LIMIT {
      return std::result::Result::Err(crate::harness_error::HarnessError::ScriptFailed {
        stage: std::string::String::from(stage),
        message: std::format!(
          "more than {} timer callbacks ran in one AdvanceTime (an interval over a long span?)",
          crate::limits::TIMER_FIRING_LIMIT
        ),
      });
    }
    let due = timers[index].due;
    let current = now(clock);
    if due > current {
      clock.forward(due - current);
    }
    let timer = timers[index].clone();
    match timer.period {
      std::option::Option::Some(period) => {
        timers[index].due = due + period;
        timers[index].seq = crate::host::next_counter::next_counter("next_timer_seq", context)
          .map_err(|error| described(error, context))?;
      }
      std::option::Option::None => {
        timers.remove(index);
      }
    }
    crate::host::write_timers::write_timers(&timers, context)
      .map_err(|error| described(error, context))?;
    timer
      .callback
      .call(&boa_engine::JsValue::undefined(), &timer.args, context)
      .map_err(|error| described(error, context))?;
    crate::drain_jobs::drain_jobs(context, stage)?;
  }
}

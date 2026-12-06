//! `kick_off`: run one kickoff step, then drain the jobs it queued.
//!
//! Three kinds: `Call` a function by path, `Dispatch` a DOM event at a node by path, and `AdvanceTime`. Either way the
//! promise jobs it queued run before the next step, because a seam's async tail is part of its behaviour.
//!
//! Revision History
//! - 2026-10-23T15:42:04Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T15:42:04Z @AI(typewright-v1 P1): `Dispatch` (the core's last-position variant) handled: the event is dispatched
//!   at the node the path names.
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): `AdvanceTime` handled (`host::advance_time`); the clock is a parameter.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Runs `kickoff` (position `index`).
pub fn kick_off(
  context: &mut boa_engine::Context,
  clock: &boa_engine::context::time::FixedClock,
  index: usize,
  kickoff: &typewright::domain::vectors::kickoff::Kickoff,
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  let stage = std::format!("kickoff {index}");
  match kickoff {
    typewright::domain::vectors::kickoff::Kickoff::Call { path, args } => {
      call_function(context, index, &stage, path, args)?;
    }
    typewright::domain::vectors::kickoff::Kickoff::Dispatch { target, event } => {
      dispatch_at(context, index, &stage, target, *event)?;
    }
    typewright::domain::vectors::kickoff::Kickoff::AdvanceTime { millis } => {
      crate::host::advance_time::advance_time(context, clock, &stage, *millis)?;
    }
  }
  crate::drain_jobs::drain_jobs(context, &stage)
}

/// Calls the function at `path` with `args`.
fn call_function(
  context: &mut boa_engine::Context,
  index: usize,
  stage: &str,
  path: &typewright::domain::vectors::global_path::GlobalPath,
  args: &[serde_json::Value],
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  let function = crate::walk_path::walk_path(path, context)
    .ok()
    .and_then(|value| value.as_object())
    .filter(|object| object.is_callable())
    .ok_or_else(|| crate::harness_error::HarnessError::NotCallable {
      index,
      path: path.to_string(),
    })?;
  let converted = args
    .iter()
    .map(|argument| crate::to_js::to_js(argument, context))
    .collect::<boa_engine::JsResult<std::vec::Vec<boa_engine::JsValue>>>()
    .map_err(|error| failed(stage, &error, context))?;
  function
    .call(&boa_engine::JsValue::undefined(), &converted, context)
    .map(|_| ())
    .map_err(|error| failed(stage, &error, context))
}

/// Dispatches `event` at the node `target` names.
fn dispatch_at(
  context: &mut boa_engine::Context,
  index: usize,
  stage: &str,
  target: &typewright::domain::vectors::global_path::GlobalPath,
  event: typewright::domain::vectors::dom_event::DomEvent,
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  let node = crate::walk_path::walk_path(target, context)
    .ok()
    .and_then(|value| value.as_object())
    .filter(|object| crate::bind::hidden::get_object(object, "__listeners", context).is_some())
    .ok_or_else(|| crate::harness_error::HarnessError::NotAnEventTarget {
      index,
      path: target.to_string(),
    })?;
  crate::dom::dispatch_event::dispatch_event(&node, event, context)
    .map_err(|error| failed(stage, &error, context))
}

/// A `ScriptFailed` at `stage` for `error`.
fn failed(
  stage: &str,
  error: &boa_engine::JsError,
  context: &mut boa_engine::Context,
) -> crate::harness_error::HarnessError {
  crate::harness_error::HarnessError::ScriptFailed {
    stage: std::string::String::from(stage),
    message: crate::describe_error::describe_error(error, context),
  }
}

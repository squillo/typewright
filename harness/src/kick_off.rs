//! `kick_off`: run one kickoff step, then drain the jobs it queued.
//!
//! Revision History
//! - 2026-10-23T15:02:48Z @AI(PRD-875-EXT P1): NEW.

/// Runs `kickoff` (position `index`).
pub fn kick_off(
  context: &mut boa_engine::Context,
  index: usize,
  kickoff: &typewright::domain::vectors::kickoff::Kickoff,
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  let stage = std::format!("kickoff {index}");
  match kickoff {
    typewright::domain::vectors::kickoff::Kickoff::Call { path, args } => {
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
        .map_err(|error| crate::harness_error::HarnessError::ScriptFailed {
          stage: stage.clone(),
          message: crate::describe_error::describe_error(&error, context),
        })?;
      function
        .call(&boa_engine::JsValue::undefined(), &converted, context)
        .map_err(|error| crate::harness_error::HarnessError::ScriptFailed {
          stage: stage.clone(),
          message: crate::describe_error::describe_error(&error, context),
        })?;
      crate::drain_jobs::drain_jobs(context, &stage)
    }
  }
}

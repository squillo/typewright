//! `settle`: read a promise the harness is waiting on after the job queue drained, and CONSUME it.
//!
//! The harness owns the promises Boa returns from its module steps (`load`, `evaluate`), so a rejection of
//! one is the harness's to report, once, by its cause. It is read as it stands: fulfilled is `Ok`; still
//! pending is a failure (a top-level `await` that never resolved); rejected is a failure carrying the
//! reason. A rejected promise is then CONSUMED: a no-op handler is attached AFTER the rejection, which
//! makes Boa fire its `Handle` operation, so the `RejectionLog` forgets it and the session is not failed a
//! second time as an unhandled rejection.
//!
//! Revision History
//! - 2026-10-23T20:05:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: `JsPromise::catch` returns a `JsResult`; the
//!   note about 0.21.1's handled flag is dropped (the harness now runs 0.22, which follows the spec).
//! - 2026-10-23T21:05:00Z @AI(typewright-v1 P1): unit tests for all three states. The pending state cannot be
//!   reached by a generated program (the model has no `await`), so the module-session tests never exercised
//!   it and mutant L10 survived them; a promise built directly with `JsPromise::new_pending` reaches it.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Ok` when `promise` fulfilled; otherwise the failure naming `stage`.
pub fn settle(
  promise: &boa_engine::object::builtins::JsPromise,
  stage: &str,
  context: &mut boa_engine::Context,
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  match promise.state() {
    boa_engine::builtins::promise::PromiseState::Fulfilled(_) => std::result::Result::Ok(()),
    boa_engine::builtins::promise::PromiseState::Pending => {
      std::result::Result::Err(crate::harness_error::HarnessError::ScriptFailed {
        stage: std::string::String::from(stage),
        message: std::string::String::from(
          "the module did not settle (a top-level await never resolved)",
        ),
      })
    }
    boa_engine::builtins::promise::PromiseState::Rejected(reason) => {
      let consume = boa_engine::NativeFunction::from_fn_ptr(|_, _, _| {
        std::result::Result::Ok(boa_engine::JsValue::undefined())
      })
      .to_js_function(context.realm());
      let _ = promise.catch(consume, context);
      let error = boa_engine::JsError::from_opaque(reason);
      std::result::Result::Err(crate::harness_error::HarnessError::ScriptFailed {
        stage: std::string::String::from(stage),
        message: crate::describe_error::describe_error(&error, context),
      })
    }
  }
}

#[cfg(test)]
mod tests {
  type Failure = std::boxed::Box<dyn std::error::Error>;

  /// A context whose host hooks are `log`, so the test can see what Boa reports as unhandled.
  fn context_with(
    log: &std::rc::Rc<crate::rejection_log::RejectionLog>,
  ) -> std::result::Result<boa_engine::Context, Failure> {
    boa_engine::Context::builder()
      .host_hooks(log.clone())
      .build()
      .map_err(|error| Failure::from(error.to_string()))
  }

  #[test]
  fn a_fulfilled_promise_settles_ok() -> std::result::Result<(), Failure> {
    // Test: a promise that already fulfilled is `Ok`.
    // Justification: the success path must not be mistaken for any failure state.
    let log = std::rc::Rc::new(crate::rejection_log::RejectionLog::default());
    let mut context = context_with(&log)?;
    let promise = boa_engine::object::builtins::JsPromise::resolve(
      boa_engine::JsValue::undefined(),
      &mut context,
    )
    .map_err(|error| Failure::from(error.to_string()))?;
    std::assert_eq!(super::settle(&promise, "artifact", &mut context), Ok(()));
    std::result::Result::Ok(())
  }

  #[test]
  fn a_promise_that_never_settles_fails_as_not_settled() -> std::result::Result<(), Failure> {
    // Test: a pending promise is a `ScriptFailed` naming the stage and saying the module did not settle.
    // Justification: a module whose top-level await never resolves has not run to completion; reporting
    // it as success would hide a program that hangs. No generated program can reach this state (the model
    // has no `await`), so it is tested on a promise built directly.
    let log = std::rc::Rc::new(crate::rejection_log::RejectionLog::default());
    let mut context = context_with(&log)?;
    let (promise, _resolvers) = boa_engine::object::builtins::JsPromise::new_pending(&mut context);
    std::assert_eq!(
      super::settle(&promise, "artifact", &mut context),
      Err(crate::harness_error::HarnessError::ScriptFailed {
        stage: std::string::String::from("artifact"),
        message: std::string::String::from(
          "the module did not settle (a top-level await never resolved)"
        ),
      })
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_rejected_promise_fails_with_its_reason_and_is_consumed() -> std::result::Result<(), Failure>
  {
    // Test: a rejected promise is a `ScriptFailed` carrying the reason, and afterwards the rejection log
    // holds nothing, though it held that rejection before.
    // Justification: the harness reports a rejection of a promise it owns exactly once, by its cause; if
    // it were left unconsumed the session would be failed a second time as an unhandled rejection with a
    // less useful message.
    let log = std::rc::Rc::new(crate::rejection_log::RejectionLog::default());
    let mut context = context_with(&log)?;
    let reason = boa_engine::JsNativeError::typ().with_message("boom");
    let promise = boa_engine::object::builtins::JsPromise::reject(reason, &mut context)
      .map_err(|error| Failure::from(error.to_string()))?;
    std::assert_eq!(
      log.unhandled().len(),
      1,
      "Boa reported the rejection as unhandled"
    );
    let outcome = super::settle(&promise, "artifact", &mut context);
    match outcome {
      Err(crate::harness_error::HarnessError::ScriptFailed { stage, message }) => {
        std::assert_eq!(stage, "artifact");
        std::assert!(message.contains("boom"), "{message}");
      }
      other => std::panic!("expected ScriptFailed, got {other:?}"),
    }
    std::assert!(
      log.unhandled().is_empty(),
      "settle must consume the rejection it reports"
    );
    std::result::Result::Ok(())
  }
}

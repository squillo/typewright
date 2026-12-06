//! `RejectionLog`: the promise rejections nobody handled, recorded instead of dropped.
//!
//! Boa ignores an unhandled rejection by default, so an `async` listener that throws would leave a
//! session looking healthy. Job-queue errors are surfaced, never discarded (§527): this host hook
//! records each rejection with no handler (its reason as text) and forgets it if a handler is added
//! later; whatever remains when the session ends fails it.
//!
//! Revision History
//! - 2026-10-23T15:02:17Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: the hook receives the typed promise object
//!   (`JsObject<Promise>`). The move to 0.22 is also the REAL fix for a false positive: 0.21.1 marked a
//!   promise handled only when a handler attached after the rejection, so a handler attached while the
//!   promise was pending (`p.then(f).catch(g)`) was reported here as unhandled; 0.22 follows the spec.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Unhandled promise rejections, oldest first.
#[derive(Debug, Default)]
pub struct RejectionLog {
  pending: std::cell::RefCell<
    std::vec::Vec<(
      boa_engine::JsObject<boa_engine::builtins::promise::Promise>,
      std::string::String,
    )>,
  >,
}

impl RejectionLog {
  /// The reasons still unhandled, oldest first.
  pub fn unhandled(&self) -> std::vec::Vec<std::string::String> {
    self
      .pending
      .borrow()
      .iter()
      .map(|(_, reason)| reason.clone())
      .collect()
  }
}

impl boa_engine::context::HostHooks for RejectionLog {
  fn promise_rejection_tracker(
    &self,
    promise: &boa_engine::JsObject<boa_engine::builtins::promise::Promise>,
    operation: boa_engine::builtins::promise::OperationType,
    context: &mut boa_engine::Context,
  ) {
    match operation {
      boa_engine::builtins::promise::OperationType::Reject => {
        let reason = boa_engine::object::builtins::JsPromise::from_object(promise.clone().upcast())
          .ok()
          .map(|settled| settled.state())
          .and_then(|state| match state {
            boa_engine::builtins::promise::PromiseState::Rejected(value) => Some(value),
            _ => None,
          })
          .map(|value| match value.to_string(context) {
            std::result::Result::Ok(text) => text.to_std_string_escaped(),
            std::result::Result::Err(_) => {
              std::string::String::from("<a rejection with no string form>")
            }
          })
          .unwrap_or_else(|| std::string::String::from("<a rejection with no reason>"));
        self.pending.borrow_mut().push((promise.clone(), reason));
      }
      boa_engine::builtins::promise::OperationType::Handle => {
        self
          .pending
          .borrow_mut()
          .retain(|(seen, _)| seen != promise);
      }
    }
  }
}

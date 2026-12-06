//! `new_context`: a fresh Boa context with the harness's limits, virtual clock and rejection log.
//!
//! One per session (a `Context` is not `Send`, so it is never shared). The clock is the caller's fixed
//! clock, so a script that reads the time sees the same instant on every run and the caller can move it
//! forward (`advance_time`); nothing else moves it. The host hooks are the rejection log, so an unhandled
//! promise rejection is recorded instead of dropped. The module loader is the session's `StubLoader`, never
//! Boa's default (which reads the file system).
//!
//! Revision History
//! - 2026-10-23T15:02:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T19:25:00Z @AI(typewright-v1 P1): the module loader is the session's `StubLoader` (a
//!   parameter), so no context can reach the file system through `import()`.
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): the clock is a parameter (it was built here), so the session
//!   runner keeps a handle to it and `AdvanceTime` can move it.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A new context: `clock` as its clock, loop / recursion / stack limits set, rejections recorded in `log`,
/// and imports served only by `loader`.
pub fn new_context(
  clock: std::rc::Rc<boa_engine::context::time::FixedClock>,
  log: std::rc::Rc<crate::rejection_log::RejectionLog>,
  loader: std::rc::Rc<crate::stub_loader::StubLoader>,
) -> std::result::Result<boa_engine::Context, crate::harness_error::HarnessError> {
  let mut context = boa_engine::Context::builder()
    .clock(clock)
    .host_hooks(log)
    .module_loader(loader)
    .build()
    .map_err(|error| crate::harness_error::HarnessError::Context {
      message: error.to_string(),
    })?;
  let limits = context.runtime_limits_mut();
  limits.set_loop_iteration_limit(crate::limits::LOOP_ITERATION_LIMIT);
  limits.set_recursion_limit(crate::limits::RECURSION_LIMIT);
  limits.set_stack_size_limit(crate::limits::STACK_SIZE_LIMIT);
  std::result::Result::Ok(context)
}

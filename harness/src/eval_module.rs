//! `eval_module`: run one ES module to completion, naming the stage if it fails.
//!
//! The module is parsed under the module grammar, then taken through Boa's three steps ONE AT A TIME,
//! through the session's `StubLoader`, with the job queue drained after each so a top-level `await`
//! settles:
//!
//! 1. LOAD the whole import graph. If a specifier was refused, the graph never finished loading and
//!    nothing ran: that is not a failure of the script, it is the recorded `Refusal::UnknownSpecifier`
//!    the vector must expect, so the session goes on and the outcome carries the refusal (never a pass).
//!    A load that fails with no refusal is a failure.
//! 2. LINK it. A link error (an import of a name the served stub does not export) is a failure: the
//!    specifier was served, so this is not a refusal.
//! 3. EVALUATE it. A throw while evaluating, or a top-level `await` that never settles, is a failure.
//!
//! The steps are taken separately, not through `Module::load_link_evaluate`, so that a refusal, a link
//! error and a throw are told apart by the step they happen in, and each promise the harness holds is
//! read as it stands and consumed (see `settle`).
//!
//! Revision History
//! - 2026-10-23T19:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:05:00Z @AI(typewright-v1 P1): the three steps are taken one at a time and each promise
//!   is read with `settle`. (The first reason given for this, that Boa 0.21.1 reported the chained
//!   promises of `load_link_evaluate` as unhandled, was Boa's handled-flag bug; the harness moved to Boa
//!   0.22 for the real fix, and the steps stay separate for the attribution above.)
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: `Module::evaluate` returns a `JsResult`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Runs `js` as an ES module whose imports `loader` serves.
pub fn eval_module(
  context: &mut boa_engine::Context,
  stage: &str,
  js: &str,
  loader: &crate::stub_loader::StubLoader,
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  let module = crate::parse_module::parse_module(context, stage, js)?;
  let loading = module.load(context);
  crate::drain_jobs::drain_jobs(context, stage)?;
  match crate::settle::settle(&loading, stage, context) {
    std::result::Result::Ok(()) => {}
    std::result::Result::Err(_) if !loader.refusals().is_empty() => {
      return std::result::Result::Ok(());
    }
    std::result::Result::Err(error) => return std::result::Result::Err(error),
  }
  module
    .link(context)
    .map_err(|error| crate::harness_error::HarnessError::ScriptFailed {
      stage: std::string::String::from(stage),
      message: crate::describe_error::describe_error(&error, context),
    })?;
  let running =
    module
      .evaluate(context)
      .map_err(|error| crate::harness_error::HarnessError::ScriptFailed {
        stage: std::string::String::from(stage),
        message: crate::describe_error::describe_error(&error, context),
      })?;
  crate::drain_jobs::drain_jobs(context, stage)?;
  crate::settle::settle(&running, stage, context)
}

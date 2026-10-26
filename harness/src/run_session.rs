//! `run_session`: run a core `ScriptSession` and return what was observed.
//!
//! In order: build a fresh context; install the console; load each prelude (classic), then the script
//! under test; drain the promise jobs; run each kickoff in order, draining after each; read each
//! requested path, strictly; then fail the session if any promise rejection went unhandled. The
//! outcome's host is the env the run left, settled (`host`), and its effects are what the host recorded
//! (navigations, HTML sink writes, fetch requests); the fixture's fetch rows answer the script's `fetch`, and a
//! `fetch` no row answers is a recorded refusal.
//!
//! The script under test runs as a classic script or as an ES module, by its kind. Imports are served
//! only by the session's declared stub modules (`StubLoader`); every specifier the engine asked for is
//! reported in the outcome (`requested_specifiers`), and every one no stub was declared for is a
//! recorded `Refusal`, so a refusal is part of what a vector must expect.
//!
//! Revision History
//! - 2026-10-23T15:02:48Z @AI(PRD-875-EXT P1): NEW. Classic scripts only; modules and host bindings follow.
//! - 2026-10-23T19:40:00Z @AI(PRD-875-EXT P1): ES modules and stub modules are bound: the artifact runs
//!   by its kind, stubs are checked and registered, and the outcome reports requested specifiers and
//!   refusals. A classic or module-kind prelude is still `Malformed`; only a seeded host stays
//!   `Unsupported`.
//! - 2026-10-24T04:00:00Z @AI(PRD-875-EXT P1): the host state is bound (`host`): storage, cookies and
//!   location are seeded from the session's `HostEnv` before any script loads, and the outcome carries the
//!   env as the run left it (`settled()`) and the effects it recorded (navigations). A seeded host is no
//!   longer refused wholesale: only FETCH ROWS stay `Unsupported`, and a location that is not a URL is
//!   `Malformed`.
//! - 2026-10-24T05:00:00Z @AI(PRD-875-EXT P1): the session owns its fixed clock and hands it to the context and to
//!   the kickoffs, so `AdvanceTime` moves the time a script reads.
//! - 2026-10-24T23:20:00Z @AI(PRD-875-EXT P1): FETCH IS BOUND: a session with fetch rows is no longer refused
//!   (`Unsupported`); `install_host` takes the whole fixture, the outcome's refusals gain the fetch refusals
//!   (`read_refusals`), and its effects gain the recorded requests. Scott's per-edit permission covered the
//!   one test that pinned the old refusal.

/// Runs `session` to an outcome, or says why it cannot.
pub fn run_session(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<
  typewright::domain::vectors::session_outcome::SessionOutcome,
  crate::harness_error::HarnessError,
> {
  refuse_what_is_not_bound(session)?;
  crate::check_stubs::check_stubs(&session.stub_modules)?;
  let rejections = std::rc::Rc::new(crate::rejection_log::RejectionLog::default());
  let loader = crate::stub_loader::StubLoader::new();
  let clock = std::rc::Rc::new(boa_engine::context::time::FixedClock::from_millis(
    crate::limits::CLOCK_START_MILLIS,
  ));
  let mut context =
    crate::new_context::new_context(clock.clone(), rejections.clone(), loader.clone())?;
  let log = crate::install_console::install_console(&mut context).map_err(|error| {
    crate::harness_error::HarnessError::Context {
      message: crate::describe_error::describe_error(&error, &mut context),
    }
  })?;
  crate::dom::install_dom::install_dom(&mut context).map_err(|error| {
    crate::harness_error::HarnessError::Context {
      message: crate::describe_error::describe_error(&error, &mut context),
    }
  })?;
  crate::host::install_host::install_host(&session.host, &mut context).map_err(|error| {
    crate::harness_error::HarnessError::Context {
      message: crate::describe_error::describe_error(&error, &mut context),
    }
  })?;
  crate::register_stubs::register_stubs(&mut context, &loader, &session.stub_modules)?;
  for (index, prelude) in session.preludes.iter().enumerate() {
    let stage = std::format!("prelude {index}");
    crate::eval_classic::eval_classic(&mut context, &stage, prelude.js())?;
  }
  match session.artifact.kind() {
    typewright::domain::artifact::script_kind::ScriptKind::Classic => {
      crate::eval_classic::eval_classic(&mut context, "artifact", session.artifact.js())?
    }
    typewright::domain::artifact::script_kind::ScriptKind::Module => {
      crate::eval_module::eval_module(&mut context, "artifact", session.artifact.js(), &loader)?
    }
  }
  crate::drain_jobs::drain_jobs(&mut context, "jobs")?;
  for (index, kickoff) in session.kickoffs.iter().enumerate() {
    crate::kick_off::kick_off(&mut context, &clock, index, kickoff)?;
  }
  let values = session
    .reads
    .iter()
    .map(|path| crate::read_one::read_one(&mut context, path))
    .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
  if let std::option::Option::Some(reason) = rejections.unhandled().into_iter().next() {
    return std::result::Result::Err(crate::harness_error::HarnessError::ScriptFailed {
      stage: std::string::String::from("jobs"),
      message: std::format!("an unhandled promise rejection: {reason}"),
    });
  }
  let console = crate::read_console::read_console(&log, &mut context).map_err(|error| {
    crate::harness_error::HarnessError::ScriptFailed {
      stage: std::string::String::from("console"),
      message: crate::describe_error::describe_error(&error, &mut context),
    }
  })?;
  let host = crate::host::read_env::read_env(&session.host.env, &mut context)?;
  let effects = crate::host::read_effects::read_effects(&mut context)?;
  let mut outcome = typewright::domain::vectors::session_outcome::SessionOutcome::empty(host);
  outcome.effects = effects;
  outcome.values = values;
  outcome.console = console;
  outcome.requested_specifiers = loader.requested();
  outcome.refusals = loader.refusals();
  // Fetch refusals follow the import refusals: an import is refused while the graph loads, before the script's own
  // fetches run, so within each kind the order is the order it happened.
  outcome
    .refusals
    .extend(crate::host::read_refusals::read_refusals(&mut context)?);
  std::result::Result::Ok(outcome)
}

/// Refuses a session that declares what the harness has not bound or cannot start from: a prelude that
/// is not classic, or a location that is not a URL.
fn refuse_what_is_not_bound(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  let classic = typewright::domain::artifact::script_kind::ScriptKind::Classic;
  if session
    .preludes
    .iter()
    .any(|prelude| prelude.kind() != classic)
  {
    return std::result::Result::Err(crate::harness_error::HarnessError::Malformed {
      reason: std::string::String::from("a prelude must be a classic script"),
    });
  }
  let href = session.host.env.location.href();
  if let std::result::Result::Err(error) = url::Url::parse(href) {
    return std::result::Result::Err(crate::harness_error::HarnessError::Malformed {
      reason: std::format!("the location `{href}` is not a URL: {error}"),
    });
  }
  std::result::Result::Ok(())
}

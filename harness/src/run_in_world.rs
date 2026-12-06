//! `run_in_world`: run a core `ScriptSession` in an environment's world and return what was observed.
//!
//! In order: build a fresh context; install the console; install the environment's world (`install_world`: the DOM
//! and the window's state only where its profile has the DOM, the rest of the host everywhere); load each prelude
//! (classic), then the script under test; drain the promise jobs; run each kickoff in order, draining after each;
//! read each requested path, strictly; then fail the session if any promise rejection went unhandled. The
//! outcome's host is the env the run left, settled (`host`), and its effects are what the host recorded
//! (navigations, HTML sink writes, fetch requests); the fixture's fetch rows answer the script's `fetch`, and a
//! `fetch` no row answers is a recorded refusal.
//!
//! The script under test runs as a classic script or as an ES module, by its kind. Imports are served
//! only by the session's declared stub modules (`StubLoader`); every specifier the engine asked for is
//! reported in the outcome (`requested_specifiers`), and every one no stub was declared for is a
//! recorded `Refusal`, so a refusal is part of what a vector must expect.
//!
//! A failure is returned as the engine threw it. `run_session` runs here in the page's world, and
//! `run_environment_session` in the world its session names, reading a name outside the profile as a typed
//! refusal (`outside_profile`).
//!
//! Revision History
//! - 2026-11-20T14:05:51Z @AI(typewright-v1 TW-10 E4, the per-environment world): NEW. `run_session`'s body, moved
//!   here unchanged but for the world: it installs `environment`'s (`install_world`), reads the env back only where
//!   the world has a document, and refuses a session whose world has no window but whose host starts with stored
//!   state or cookies.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Runs `session` in `environment`'s world to an outcome, or says why it cannot.
pub(crate) fn run_in_world(
  session: &typewright::domain::vectors::script_session::ScriptSession,
  environment: typewright::domain::environment::target_environment::Environment,
) -> std::result::Result<
  typewright::domain::vectors::session_outcome::SessionOutcome,
  crate::harness_error::HarnessError,
> {
  refuse_what_is_not_bound(session, environment)?;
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
  let document = crate::install_world::install_world(environment, &session.host, &mut context)
    .map_err(|error| crate::harness_error::HarnessError::Context {
      message: crate::describe_error::describe_error(&error, &mut context),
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
  // A world without a document has no storage and no cookies, and its session was refused unless it started
  // with none, so the env it leaves is the one it started from.
  let host = match &document {
    std::option::Option::Some(document) => {
      crate::host::read_env::read_env(&session.host.env, document, &mut context)?
    }
    std::option::Option::None => session.host.env.settled(),
  };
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
/// is not classic, a location that is not a URL, or stored state or cookies in a world with no window.
fn refuse_what_is_not_bound(
  session: &typewright::domain::vectors::script_session::ScriptSession,
  environment: typewright::domain::environment::target_environment::Environment,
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
  let windowless =
    !typewright::domain::environment::environment_profile::EnvironmentProfile::of(environment)
      .has(typewright::domain::environment::capability::Capability::Dom);
  let bare =
    typewright::domain::vectors::host::host_env::HostEnv::empty(session.host.env.location.clone());
  if windowless && session.host.env != bare {
    return std::result::Result::Err(crate::harness_error::HarnessError::Malformed {
      reason: std::format!(
        "a {environment} has no window, so its host cannot start with stored state or cookies"
      ),
    });
  }
  std::result::Result::Ok(())
}

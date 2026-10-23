//! `run_session`: run a core `ScriptSession` and return what was observed.
//!
//! In order: build a fresh context; install the console; load each prelude (classic), then the script
//! under test; drain the promise jobs; run each kickoff in order, draining after each; read each
//! requested path, strictly; then fail the session if any promise rejection went unhandled. The
//! outcome's host is the fixture's, settled, because no host binding exists yet to change it: a session
//! that seeds storage, cookies or fetch rows is REFUSED as unsupported rather than silently ignored.
//!
//! Revision History
//! - 2026-10-23T15:02:48Z @AI(PRD-875-EXT P1): NEW. Classic scripts only; modules and host bindings follow.

/// Runs `session` to an outcome, or says why it cannot.
pub fn run_session(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<
  typewright::domain::vectors::session_outcome::SessionOutcome,
  crate::harness_error::HarnessError,
> {
  refuse_what_is_not_bound(session)?;
  let rejections = std::rc::Rc::new(crate::rejection_log::RejectionLog::default());
  let mut context = crate::new_context::new_context(rejections.clone())?;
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
  for (index, prelude) in session.preludes.iter().enumerate() {
    let stage = std::format!("prelude {index}");
    crate::eval_classic::eval_classic(&mut context, &stage, prelude.js())?;
  }
  crate::eval_classic::eval_classic(&mut context, "artifact", session.artifact.js())?;
  crate::drain_jobs::drain_jobs(&mut context, "jobs")?;
  for (index, kickoff) in session.kickoffs.iter().enumerate() {
    crate::kick_off::kick_off(&mut context, index, kickoff)?;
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
  let mut outcome =
    typewright::domain::vectors::session_outcome::SessionOutcome::empty(session.host.env.settled());
  outcome.values = values;
  outcome.console = console;
  std::result::Result::Ok(outcome)
}

/// Refuses a session that declares what the harness has not bound: a malformed kind, ES modules, stub
/// modules, or a seeded host.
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
  if session.artifact.kind() != classic || !session.stub_modules.is_empty() {
    return std::result::Result::Err(crate::harness_error::HarnessError::Unsupported {
      what: std::string::String::from("ES modules and stub modules"),
    });
  }
  let env = &session.host.env;
  let seeded = !env.local_storage.entries.is_empty()
    || !env.session_storage.entries.is_empty()
    || !env.cookies.cookies.is_empty()
    || !session.host.fetch.rows.is_empty();
  if seeded {
    return std::result::Result::Err(crate::harness_error::HarnessError::Unsupported {
      what: std::string::String::from("a seeded host (storage, cookies, fetch rows)"),
    });
  }
  std::result::Result::Ok(())
}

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
//! A `ScriptSession` names no environment, so it runs in the world the harness has always built, which is the
//! page's: the DOM and the whole host (`run_in_world` with `Environment::Page`). A failure is returned as the
//! engine threw it, a name outside the page's profile included; a session that names its environment runs through
//! `run_environment_session` instead (TW-10 E4).
//!
//! Revision History
//! - 2026-10-23T15:02:48Z @AI(typewright-v1 P1): NEW. Classic scripts only; modules and host bindings follow.
//! - 2026-10-23T19:40:00Z @AI(typewright-v1 P1): ES modules and stub modules are bound: the artifact runs
//!   by its kind, stubs are checked and registered, and the outcome reports requested specifiers and
//!   refusals. A classic or module-kind prelude is still `Malformed`; only a seeded host stays
//!   `Unsupported`.
//! - 2026-10-24T04:00:00Z @AI(typewright-v1 P1): the host state is bound (`host`): storage, cookies and
//!   location are seeded from the session's `HostEnv` before any script loads, and the outcome carries the
//!   env as the run left it (`settled()`) and the effects it recorded (navigations). A seeded host is no
//!   longer refused wholesale: only FETCH ROWS stay `Unsupported`, and a location that is not a URL is
//!   `Malformed`.
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): the session owns its fixed clock and hands it to the context and to
//!   the kickoffs, so `AdvanceTime` moves the time a script reads.
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): FETCH IS BOUND: a session with fetch rows is no longer refused
//!   (`Unsupported`); `install_host` takes the whole fixture, the outcome's refusals gain the fetch refusals
//!   (`read_refusals`), and its effects gain the recorded requests. the owner's per-edit permission covered the
//!   one test that pinned the old refusal.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the per-environment world): the body moved to `run_in_world`,
//!   which this calls with the page's environment, so the run is the one it was; the world is built by
//!   `install_world`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Runs `session` to an outcome, or says why it cannot.
pub fn run_session(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<
  typewright::domain::vectors::session_outcome::SessionOutcome,
  crate::harness_error::HarnessError,
> {
  crate::run_in_world::run_in_world(
    session,
    typewright::domain::environment::target_environment::Environment::Page,
  )
}

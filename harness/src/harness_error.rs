//! `HarnessError`: every way a session can fail to produce an outcome.
//!
//! A failure is a value naming its cause. None of these is ever coerced into a passing outcome.
//!
//! Revision History
//! - 2026-10-23T15:00:30Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:03:28Z @AI(typewright-v1 TW-10 E4, the typed run-time refusal): `OutsideProfile`, LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A session that could not be run to an outcome.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HarnessError {
  /// Boa refused to build the context.
  #[error("could not build the Boa context: {message}")]
  Context {
    /// Boa's own message.
    message: std::string::String,
  },
  /// A script, a job, or a kickoff threw, or a runtime limit was hit.
  #[error("{stage} failed: {message}")]
  ScriptFailed {
    /// Which step of the session failed (`prelude 0`, `artifact`, `jobs`, `kickoff 1`, ...).
    stage: std::string::String,
    /// What was thrown.
    message: std::string::String,
  },
  /// A kickoff named a path that does not resolve to a function.
  #[error("kickoff {index}: `{path}` is not a function")]
  NotCallable {
    /// The kickoff's position.
    index: usize,
    /// The path as a dotted string.
    path: std::string::String,
  },
  /// A dispatch kickoff named a path that does not resolve to an event target (a DOM node).
  #[error("kickoff {index}: `{path}` is not an event target")]
  NotAnEventTarget {
    /// The kickoff position.
    index: usize,
    /// The path as a dotted string.
    path: std::string::String,
  },
  /// A read found a value JSON cannot hold (a function, a symbol, a bigint, a cycle, a non-finite
  /// number, a Date, a Map, a class instance...). Refused, never coerced.
  #[error("read `{path}` found a value JSON cannot hold: {reason}")]
  UnreadableValue {
    /// The path as a dotted string.
    path: std::string::String,
    /// Why the value cannot be read.
    reason: std::string::String,
  },
  /// The session is malformed (a prelude that is not a classic script, ...). Reported, never loaded.
  #[error("malformed session: {reason}")]
  Malformed {
    /// What is wrong.
    reason: std::string::String,
  },
  /// The session declared something this harness has not bound yet.
  #[error("not supported yet: {what}")]
  Unsupported {
    /// What was declared.
    what: std::string::String,
  },
  /// A script named a name outside its environment's profile (TW-10 E4): the audit's own refusal, read from the
  /// run instead of left as the engine's raw `ReferenceError`. Only `run_environment_session` returns it.
  #[error("{stage} failed: {refusal}")]
  OutsideProfile {
    /// Which step of the session failed (`prelude 0`, `artifact`, `jobs`, `kickoff 1`, ...).
    stage: std::string::String,
    /// The name, the capability it is filed under, and the environment that lacks it.
    refusal: typewright::domain::environment::environment_refusal::EnvironmentRefusal,
  },
}

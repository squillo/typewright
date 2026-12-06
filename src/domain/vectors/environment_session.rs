//! `EnvironmentSession`: a `ScriptSession` and the environment it runs in (TW-10 E4).
//!
//! It is the session's sibling, not a field on it: `ScriptSession` is built by struct literal at its sites and is
//! not `#[non_exhaustive]`, so a new field would break every one of them (ENV-BIFURCATION plan §3.2). An executor
//! that runs one builds the world `environment`'s profile has and nothing outside it, and reads a name outside the
//! profile as the audit's typed refusal. The consumer's composition root chooses the environment (the design book
//! ch15 §427): there is no default, and a `ScriptSession` alone names none.
//!
//! Revision History
//! - 2026-11-20T14:00:43Z @AI(typewright-v1 TW-10 E4, the sibling session shape): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A session and the environment it runs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentSession {
  /// Where the script runs: what its world holds, and what is refused.
  pub environment: crate::domain::environment::target_environment::Environment,
  /// What runs.
  pub session: crate::domain::vectors::script_session::ScriptSession,
}

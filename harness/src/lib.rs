//! typewright-boa: the one Boa harness.
//!
//! Runs a core `ScriptSession` in a fresh Boa `Context` and returns the core's `SessionOutcome`. A Rust
//! `RoundTripVector` is accepted only when [`run_session::run_session`] returns what Rust expected
//! (the design book ch15 §527 "The law"). One context per session, never shared: a Boa `Context` is neither
//! `Send` nor `Sync`, so there is no lock here (§10).
//!
//! Every refusal is typed: a script that throws, a loop or recursion past the limits, and a value JSON
//! cannot hold are each an error naming the cause, never a pass. A host API the harness has not bound
//! yet is a script `ReferenceError`, which is a failed run, so a green vector never claims what it did not
//! run.
//!
//! A session that names its environment (`EnvironmentSession`) runs through
//! [`run_environment_session::run_environment_session`] instead, in a world that holds only what the environment's
//! profile has; a name outside the profile is refused with the audit's typed refusal (TW-10 E4).
//!
//! DEV-ONLY: it links a JavaScript engine, so nothing that ships may depend on it (§527).
//!
//! Revision History
//! - 2026-10-23T15:00:30Z @AI(typewright-v1 P1): NEW. Classic scripts, kickoffs, strict reads, console, limits.
//! - 2026-10-23T19:30:00Z @AI(typewright-v1 P1): ES modules: `eval_module`, `parse_module` and
//!   `stub_loader` (the loader every context now carries).
//! - 2026-11-15T07:50:00Z @AI(typewright-v1 TW-12): `kit`, the public test kit, declared.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4): `bind` (the binding toolkit, out of `dom/`), `test_world` (out of `dom/`), `install_world`, `outside_profile`, `run_in_world` and `run_environment_session` declared; the prose names the second door.
//! - 2026-12-03T23:22:48Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Mark the serde dependency of the differential tests.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

#![forbid(unsafe_code)]

pub mod check_stubs;
pub mod describe_error;
pub mod dom;
pub mod drain_jobs;
pub mod eval_classic;
pub mod eval_module;
pub mod from_js;
pub mod harness_error;
pub mod host;
pub mod install_console;
pub mod kick_off;
pub mod kit;
pub mod limits;
pub mod new_context;
pub mod node_view;
pub mod parse_module;
pub mod read_console;
pub mod read_one;
pub mod register_stubs;
pub mod rejection_log;
pub mod run_session;
pub mod run_vector;
pub mod selector;
pub mod selector_error;
pub mod selector_matches;
pub mod settle;
pub mod stub_loader;
pub mod to_js;
pub mod vector_failure;
pub mod walk_path;
// TW-10 E4: the binding toolkit, moved out of `dom/` so the host state binds without naming the DOM.
pub mod bind;
// TW-10 E4: the test page world, moved out of `dom/`: the DOM's tests and the host's tests both run in it.
#[cfg(test)]
pub(crate) mod test_world;
// TW-10 E4: an environment's world, built from its profile.
pub mod install_world;
// TW-10 E4: a failure on a name outside the profile, read as the audit's typed refusal.
pub mod outside_profile;
// TW-10 E4: the shared runner, in the world an environment names.
pub(crate) mod run_in_world;
// TW-10 E4: the door for a session that names its environment.
pub mod run_environment_session;

// The integration tests derive the reference wire types.
#[cfg(test)]
extern crate serde as _;

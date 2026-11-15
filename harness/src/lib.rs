//! typewright-boa: the one Boa harness.
//!
//! Runs a core `ScriptSession` in a fresh Boa `Context` and returns the core's `SessionOutcome`. A Rust
//! `RoundTripVector` is accepted only when [`run_session::run_session`] returns what Rust expected
//! (SQUILLO_BOOK ch15 §527 "The law"). One context per session, never shared: a Boa `Context` is neither
//! `Send` nor `Sync`, so there is no lock here (§10).
//!
//! Every refusal is typed: a script that throws, a loop or recursion past the limits, and a value JSON
//! cannot hold are each an error naming the cause, never a pass. A host API the harness has not bound
//! yet is a script `ReferenceError`, which is a failed run, so a green vector never claims what it did not
//! run.
//!
//! DEV-ONLY: it links a JavaScript engine, so nothing that ships may depend on it (§527).
//!
//! Revision History
//! - 2026-10-23T15:00:30Z @AI(PRD-875-EXT P1): NEW. Classic scripts, kickoffs, strict reads, console, limits.
//! - 2026-10-23T19:30:00Z @AI(PRD-875-EXT P1): ES modules: `eval_module`, `parse_module` and
//!   `stub_loader` (the loader every context now carries).
//! - 2026-11-15T07:50:00Z @AI(PRD-875-EXT TW-12): `kit`, the public test kit, declared.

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

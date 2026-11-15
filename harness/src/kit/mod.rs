//! The test kit: what a consumer's test calls, so it never writes a `ScriptSession` literal or a run
//! helper of its own (PRD-875-EXT TW-12; SQUILLO_BOOK ch15 §527: no surface builds its own harness
//! plumbing).
//!
//! Three layers, each one item per file:
//! - BUILD a session: `session_builder::SessionBuilder` (the ONLY place that writes the struct literal),
//!   `global_path::global_path`.
//! - RUN and READ: `read_values::read_values`, `refusal_of::refusal_of`, `is_undefined::is_undefined`,
//!   `thrown::thrown`.
//! - ASSERT in one call: `assert_reads::assert_reads`, `assert_fails::assert_fails`,
//!   `assert_pins::assert_pins`.
//! - STATEMENTS a test needs to observe a script: `publish_call::publish_call`, `set_global::set_global`,
//!   `caught::caught`.
//!
//! NOT HERE, on purpose. The expression and statement builders already have one home,
//! `typewright::examples::l0`: `id` (a name), `dot`, `call`, `apply`, `eq`, `plus`, `or`, `bind`, `arrow`,
//! `run`, `set`, `cell`, `replace`. A test calls those directly; this kit re-exports nothing and copies
//! none of them. The failure type is `typewright::examples::l0::Failure`, the same boxed error.
//!
//! Every script a test runs is printed by the generator from model values. The kit has no way to pass
//! JavaScript text.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(PRD-875-EXT TW-12): NEW.

pub mod assert_fails;
pub mod assert_pins;
pub mod assert_reads;
pub mod caught;
pub mod global_path;
pub mod is_undefined;
pub mod publish_call;
pub mod read_values;
pub mod refusal_of;
pub mod session_builder;
pub mod set_global;
pub mod thrown;

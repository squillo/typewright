//! The test kit: what a consumer's test calls, so it never writes a `ScriptSession` literal or a run
//! helper of its own (typewright-v1 TW-12; the design book ch15 §527: no surface builds its own harness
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
//! - A PAGE and its EVENTS: `node::node`, `element::element`, `attach::attach`, `nest::nest`,
//!   `on_page::on_page`, `call_method::call_method`, `instance_of::instance_of`, `listener_of::listener_of`,
//!   `listen::listen` with `log_label::log_label`, and the kickoff `dispatch::dispatch`.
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
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-11-15T08:40:00Z @AI(typewright-v1 TW-12): the DOM and event vocabulary, eleven items promoted from the suite.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
// The DOM and event vocabulary, promoted from the suite (2026-11-15).
pub mod attach;
pub mod call_method;
pub mod dispatch;
pub mod element;
pub mod instance_of;
pub mod listen;
pub mod listener_of;
pub mod log_label;
pub mod nest;
pub mod node;
pub mod on_page;

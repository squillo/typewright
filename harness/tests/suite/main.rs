//! The harness's integration tests, ONE test binary.
//!
//! Every integration test of the Boa harness used to be its own file under `tests/`, and cargo makes each of
//! those a separate binary. Each binary statically links Boa (36 MB), and measured on this box a link costs
//! about 15 s of wall time and ~6 s of kernel time: twelve of them made a rebuild after one touched file take
//! 52 to 70 s, and the mutation gate pays that rebuild once PER MUTANT (about 420 of them). Cargo treats
//! `tests/<directory>/main.rs` as one test target, so the twelve files are modules here and the link is paid
//! once. The tests are unchanged: the same 177 functions, one per `#[test]`, now at `module::name`.
//!
//! `cargo test --test suite` runs all of them; `cargo test --test suite -- dom_attributes` runs one module.
//! The helpers shared by every module are in `common`. The `extern crate` markers keep
//! `unused_crate_dependencies` quiet for this one target (the library uses these crates, the tests do not).
//!
//! Revision History
//! - 2026-10-24T23:10:00Z @AI(PRD-875-EXT P1): NEW. The twelve test files moved here from `tests/*.rs`.
//! - 2026-10-24T20:50:00Z @AI(PRD-875-EXT P1): `dom_selectors` added (13 modules).
//! - 2026-10-24T22:30:00Z @AI(PRD-875-EXT P1): `dom_nodes` added (14 modules).
//! - 2026-10-24T23:40:00Z @AI(PRD-875-EXT P1): `host_fetch` added (15 modules).

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.
extern crate boa_engine as _;
extern crate thiserror as _;
extern crate url as _;

mod common;
mod dom_attributes;
mod dom_events;
mod dom_media;
mod dom_nodes;
mod dom_selectors;
mod dom_sinks;
mod dom_tree;
mod host_fetch;
mod host_state;
mod host_timers;
mod host_window;
mod modules;
mod reads_and_limits;
mod session;
mod vectors;

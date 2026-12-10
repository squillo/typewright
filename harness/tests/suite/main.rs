//! The harness's integration tests, ONE test binary.
//!
//! Every integration test of the Boa harness used to be its own file under `tests/`, and cargo makes each of
//! those a separate binary. Each binary statically links Boa (36 MB), and measured on this box a link costs
//! about 15 s of wall time and ~6 s of kernel time: twelve of them made a rebuild after one touched file take
//! 52 to 70 s, and the mutation gate pays that rebuild once PER MUTANT (about 420 of them). Cargo treats
//! `tests/<directory>/main.rs` as one test target, so the twelve files are modules here and the link is paid
//! once. The tests are unchanged: the same functions, one per `#[test]`, now at `module::name`. How many
//! there are is not written here, because a written count goes stale: `cargo test --test suite -- --list`
//! prints one line per test of this binary, and that listing is the count.
//!
//! `cargo test --test suite` runs all of them; `cargo test --test suite -- dom_attributes` runs one module.
//! The helpers shared by every module are in `common`. The `extern crate` markers keep
//! `unused_crate_dependencies` quiet for this one target (the library uses these crates, the tests do not).
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Run the typed control programs against the DOM host.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): NEW. The twelve test files moved here from `tests/*.rs`.
//! - 2026-10-24T20:50:00Z @AI(typewright-v1 P1): `dom_selectors` added (13 modules).
//! - 2026-10-24T22:30:00Z @AI(typewright-v1 P1): `dom_nodes` added (14 modules).
//! - 2026-10-24T23:40:00Z @AI(typewright-v1 P1): `host_fetch` added (15 modules).
//! - 2026-11-05T14:54:08Z @AI(typewright-v1 D0): `end_to_end` and `examples_tour` added; the doc no longer writes a count of the test functions (it names how to list them).
//! - 2026-11-08T22:37:52Z @AI(typewright-v1 A2, lane C): `host_publish` added (the `publish` host capability tests).
//! - 2026-11-20T01:15:46Z @AI(typewright-v1, the closed theme read, on the owner's ruling Q145): `theme_hook` added (the generated SvelteKit theme hook, run with a request double).
//! - 2026-11-20T14:27:01Z @AI(typewright-v1 TW-10 E4): `environments` added (each environment's world and the typed run-time refusal).
//! - 2026-11-28T21:07:28Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): include the object and class initialization vectors.
//! - 2026-11-28T21:11:18Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Register the foreign script vectors.
//! - 2026-12-01T01:52:03Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): `dom_aria` declared, appended LAST: the ARIA properties the host reflects, and the typed ARIA program run in Boa.
//! - 2026-12-01T18:23:24Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): `typed_conversions` declared, appended LAST: the typed `String()`, `Number()`, `Date.now()` and `includes` program run in Boa.
//! - 2026-12-01T18:44:44Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): `dom_walk` declared, appended LAST: the typed walk over a page's buttons run in Boa.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-03T21:13:35Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Compare list decoders with serde_json.
//! - 2026-12-04T03:26:42Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Register the interval tests.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:32:09Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `ts_rs_bindings`, appended last: the shared-declaration program run through Boa.
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `typed_content_text`, appended last: a content script's string operations run over many texts.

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
mod end_to_end;
mod examples_tour;
mod host_fetch;
mod host_publish;
mod host_state;
mod host_timers;
mod host_window;
mod modules;
mod reads_and_limits;
mod session;
mod theme_hook;
mod vectors;
// TW-10 E4: the four environments' worlds and the typed run-time refusal.
mod environments;
// Fresh object properties and static initialization.
mod object_literals;
// A constant external script and a supplied host function.
mod foreign_script;
// G4: ARIA state, reflected as attributes, and the typed ARIA program.
mod dom_aria;
// G8: the typed `String()`, `Number()`, `Date.now()` and `includes` program.
mod typed_conversions;
// G9: the typed walk over a page's buttons.
mod dom_walk;

// The typed debounce schedules one save after two clicks.
mod typed_debounce;

// Check JSON decoders against the Rust wire reader.
mod decode_bytes;

// Accessible control construction and activation.
mod accessible_controls;

// Repeating timers and sealed interval cells.
mod typed_interval;

// ts-rs's shared declarations, imported, with the serde trace's decoder run.
mod ts_rs_bindings;

// G16: a content script's string operations, run over many texts.
mod typed_content_text;

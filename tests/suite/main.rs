//! The crate's integration tests, ONE test binary.
//!
//! Every integration test of the crate used to be its own file under `tests/`, and cargo makes each of those a
//! separate binary: eighteen links in every `cargo test`, ten binaries built for each mutant of the `printer` gate,
//! and on the M1 each new binary waits for Gatekeeper before it runs. Cargo treats `tests/<directory>/main.rs` as one
//! test target, so the eighteen files are modules here and the link is paid once, as the harness's suite already does.
//! The tests are the same functions, now at `module::name`. A body differs only where it names a shared corpus
//! module: it reaches it by its path from here (`crate::corpus`, `crate::component`, `crate::corpus_environment`,
//! `crate::corpus_typed`, `crate::corpus_imports`), because one file may be loaded as one module only (clippy's
//! `duplicate_mod`). How many tests there are is not written here, because a written count goes stale:
//! `cargo test --test suite -- --list` prints one line per test.
//!
//! `cargo test --test suite` runs all of them; `cargo test --test suite -- typed_script::` runs one module. The DOM
//! modules are built only with their features: `dom_members` and `dom_markers` with `dom-all`, `dom_areas`,
//! `typed_aria` and `typed_conversions` with `dom-core`, and `typed_walk` with `dom-ui-events`. The crate's mutation
//! judges skip four modules (`mutate/src/gates.rs`): `book_samples` and `examples_tour` read the book, the README and
//! the repository's top directory, which no key covers, and `typed_compile_fail` and `typed_backstop` run trybuild, a
//! build per case. `typed_backstop` is the only test that sees a weakened backstop, so it is the whole judge of its own
//! gate, `backstop`, the last in the table. The `extern crate` markers keep `unused_crate_dependencies` quiet for this one target (the library uses these crates,
//! the tests do not).
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Exercise construction of both finished controls.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): NEW. The eighteen test files moved here from `tests/*.rs`, one module each.
//! - 2026-11-28T21:09:51Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Register the consumer contract tests.
//! - 2026-11-29T21:43:48Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): declare `corpus_typed`, the writer that labels a typed-layer pair (the doc names it beside the other corpus modules).
//! - 2026-12-01T01:48:28Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): declare `typed_aria`, appended LAST with `dom-core`: ARIA state written through the generated `ARIAMixin` properties (the doc names its gate beside the other DOM modules).
//! - 2026-12-01T18:14:01Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): declare `typed_conversions`, appended LAST with `dom-core`: `String()`, `Number()`, `Date.now()` and `includes` in one typed program (the doc names its gate beside the other DOM modules).
//! - 2026-12-01T18:31:26Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): declare `typed_walk`, appended LAST with `dom-ui-events`: a page's named buttons walked with `Block::walk` (the doc names its gate beside the other DOM modules).
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-03T20:41:53Z @AI(typewright-v1 G8, on the owner's ruling "Guard NaN and blank (Recommended)"): Pin number guards and array refusals.
//! - 2026-12-03T21:00:47Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-03T21:13:35Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Compare list decoders with serde_json.
//! - 2026-12-03T21:33:31Z @AI(typewright-v1 G7, on the owner's ruling "data_record! macro (Recommended)"): Check names, field views and declarations without a network request.
//! - 2026-12-03T21:11:21Z @AI(typewright-v1 G10, on the owner's ruling "Right after the model (Recommended)"): Construct a list item containing text before insertion.
//! - 2026-12-03T21:03:33Z @AI(typewright-v1 G10, on the owner's ruling "Right after the model (Recommended)"): Append only text admitted by the receiver.
//! - 2026-12-03T21:35:39Z @AI(typewright-v1 accessible construction, on the owner's ruling "Right after the model (Recommended)"): Require a nonblank label when constructing a native button.
//! - 2026-12-03T23:16:00Z @AI(typewright-v1 10, on the owner's ruling "Move to the consumer (Recommended)"): Drop the consumer-owned guard link.
//! - 2026-12-04T03:26:42Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Register the interval tests.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:31:51Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `ts_rs_bindings`, appended last with `ts-rs`.
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `typed_content_text`, appended last: a content script's string operations and its storage-change listener.
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `typed_forward`, appended last: mutually recursive top-level functions through forward handles.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `typed_state`, appended last with `serde-trace`: a state record of typed fields, written in place.
//! - 2026-12-10T14:05:45Z @AI(typewright-v1 G22 for the STC content script, on the owner's ruling "Bounded recursion"): `typed_bounded`, appended last with `dom-core`: bounded self-recursion and `slice`.
//! - 2026-12-12T17:01:22Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): declare `corpus_imports`, appended last: the directory beside the corpus holding the files a program imports (the doc names it beside the other corpus modules); and `module_declarations`, appended last: the popup's module calls get the declaration their contract prints.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): `typed_backstop`, appended last: the sealed macros' backstop, a trybuild suite that BUILDS (one pass case), which the mutation judges run.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the module doc says the crate's judges skip `typed_backstop` too, and that it is the whole judge of the `backstop` gate; no code changed.
//! - 2026-12-14T13:10:19Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Allow it, prove at run (Recommended)"): `typed_nested_forward`, appended last: forward functions in an `if` and in an arrow's body, byte-pinned and written to the corpus as a classic script and as a module.
//! - 2026-12-24T22:16:42Z @AI(typewright-v1 0.2.0 Phase D step (b), lane take-in): `typed_throw`, appended last: a typed program that throws `new Error(..)`, pinned and written to the corpus.
//! - 2026-12-27T23:29:47Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): `typed_shadow_host` appended last.
//! - 2026-12-28T04:47:10Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): `typed_publish_global`, appended last: a content script that installs its overlay once and publishes its entries on `globalThis`, pinned and written to the corpus.
//! - 2026-12-28T15:18:20Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)"): `typed_mutation_observer`, appended last.
//! - 2026-12-28T17:01:07Z @AI(typewright-v1 0.2.0 overlay promise and compare, on the owner's rulings "resolve + Error reject (Recommended)" and "Two, as named (Recommended)"): `typed_promise`, appended last.
//! - 2026-12-28T18:31:20Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's rulings "Generated, with duration (Recommended)" and "Drop no-op keys, 438 (Recommended)"): `typed_animate`, appended last.
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)", "Sibling builders (Recommended)" and "TryGiven (Recommended)"): `typed_value_try`, appended last.
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): `typed_own_arguments`, appended last.
//! - 2026-12-29T07:10:16Z @AI(typewright-v1 0.2.0 lane M nullish coalescing, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)"): `typed_fallback`, appended last, with `dom-core`.
//! - 2026-12-30T02:15:50Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "0 and 3-5 (Recommended)"): `typed_value_arrows`, appended last.
//! - 2026-12-30T04:15:00Z @AI(typewright-v1 0.2.0 Phase D step (b), number operators): `typed_number_operators`, appended last.
//! - 2026-12-30T16:56:10Z @AI(typewright-v1 0.2.0 Phase D step (b), value guards, on the owner's ruling "Value guards (Recommended)"): `typed_find_first`, appended last with `dom-core`.
//! - 2026-12-30T19:32:29Z @AI(typewright-v1 0.2.0 Phase D step (b), TsRecord NonNull for the web i18n store, on the owner's ruling "Make it NonNull (Recommended)"): `typed_nested_record`, appended last.
//! - 2026-12-31T15:54:00Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): `typed_optional_chain`, appended last.

// The library's dependencies the tests do not name; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate thiserror as _;
extern crate unicode_ident as _;
extern crate unicode_normalization as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;
// Present only when the optional `serde-trace` feature is on (an `--all-features` leg).
#[cfg(feature = "serde-trace")]
extern crate serde as _;
#[cfg(feature = "serde-trace")]
extern crate serde_reflection as _;

// The Svelte component digest and its corpus writer, pinned by `printer_digest`.
#[path = "../corpus/component.rs"]
mod component;
// The corpus the pin tests write for the independent verifiers, with the model-side digest.
#[path = "../corpus/mod.rs"]
mod corpus;
// The labelled corpus writer (TW-10 E6), for the specimens that name their environment.
#[path = "../corpus/environment.rs"]
mod corpus_environment;

mod book_samples;
#[cfg(feature = "dom-core")]
mod dom_areas;
#[cfg(feature = "dom-all")]
mod dom_markers;
#[cfg(feature = "dom-all")]
mod dom_members;
mod encoder_properties;
mod erasure_projection;
mod examples_tour;
mod hex_graph;
mod html_sink;
mod printer_digest;
mod printer_roundtrip;
mod svelte_printer;
mod tripwires;
mod typed_compile_fail;
mod typed_listeners;
mod typed_modules;
mod typed_primary_gate;
mod typed_script;

// Foreign globals and constant script sources.
mod foreign_globals;
// The corpus writer that labels a pair built through the typed layer.
#[path = "../corpus/typed.rs"]
mod corpus_typed;
// ARIA state written through the generated `ARIAMixin` properties (tour gap G4).
#[cfg(feature = "dom-core")]
mod typed_aria;
// `String()`, `Number()`, `Date.now()` and `includes` in one typed program (tour gap G8).
#[cfg(feature = "dom-core")]
mod typed_conversions;
// A page's buttons walked with `Block::walk` (tour gap G9).
#[cfg(feature = "dom-ui-events")]
mod typed_walk;

// The typed debounce schedules one save after two clicks.
#[cfg(all(feature = "dom-window", feature = "dom-files-storage"))]
mod typed_debounce;

// Checked numeric conversion and nullable array inference.
mod guard_number;

// Promise adoption for a fetched JSON body.
#[cfg(feature = "dom-net")]
mod response_body;

// Data-model decoder programs.
mod decode_bytes;

// Checked record views.
#[cfg(feature = "serde-trace")]
mod checked_page;

// A completed list child.
#[cfg(feature = "dom-html")]
mod append_list_item;

// Append a fresh text child to a checked receiver.
#[cfg(feature = "dom-html")]
mod append_text;

// Named native button construction.
#[cfg(feature = "dom-html")]
mod named_button;

// Whole accessible controls and their printed programs.
mod accessible_controls;

// Repeating timers and sealed interval cells.
#[cfg(all(feature = "dom-window", feature = "dom-files-storage"))]
mod typed_interval;

// ts-rs's shared declarations, imported after the agreement check.
#[cfg(feature = "ts-rs")]
mod ts_rs_bindings;

// A content script's string operations and its storage-change listener (G16-G17).
mod typed_content_text;

// Mutually recursive top-level functions through forward handles (G20).
mod typed_forward;

// A state record of typed fields, read and written in place (G21); its decoded-record field needs `serde-trace`.
#[cfg(feature = "serde-trace")]
mod typed_state;

// Bounded self-recursion through forward handles, and `slice` (G22); the counted walk reads `parentNode`.
#[cfg(feature = "dom-core")]
mod typed_bounded;

// The files a corpus program imports, beside the corpus, for the strict TypeScript check.
#[path = "../corpus/imports.rs"]
mod corpus_imports;

// The declaration of a module a corpus program imports, printed from its contract, for the strict TypeScript check.
mod module_declarations;

// The sealed macros' backstop: a bypassed seal still fails the build (trybuild, build mode; the judges run it).
mod typed_backstop;

// Forward functions inside an `if` and an arrow's body, printed alike as a classic script and as a module.
mod typed_nested_forward;

// A content script's overlay host: a closed shadow root holding a menu, mounted under the document element.
#[cfg(feature = "dom-html")]
mod typed_shadow_host;
// A typed program that throws `new Error(..)` in an arrow and at its root, pinned and written to the corpus.
mod typed_throw;
// A content script that installs its overlay once and publishes its entries on `globalThis`, pinned and written to
// the corpus.
#[cfg(feature = "dom-html")]
mod typed_publish_global;
// A content script that watches the document element's children with a `MutationObserver` built from its single
// constructor, pinned and written to the corpus.
#[cfg(feature = "dom-html")]
mod typed_mutation_observer;
// A promise settled from a comparison of two numbers, pinned and written to the corpus.
mod typed_promise;
// An element animated through typed keyframes, with its options or a duration, pinned and written to the corpus.
#[cfg(all(feature = "dom-html", feature = "dom-animation"))]
mod typed_animate;
// Four arrows whose bodies each end in a value try, one from each `*_given` builder, pinned and written to the corpus.
mod typed_value_try;

// A function body that pushes its own `arguments` onto a host queue, pinned and written to the corpus.
mod typed_own_arguments;

// A value that may be missing, given a fallback with `??`, pinned and written to the corpus.
#[cfg(feature = "dom-core")]
mod typed_fallback;

// Four value arrows of no parameters and of three to five, each called, pinned and written to the corpus.
mod typed_value_arrows;

// The number operators, each in one calculation, pinned and written to the corpus.
mod typed_number_operators;

// Find-first as a bounded recursion through value guards, pinned and written to the corpus.
#[cfg(feature = "dom-core")]
mod typed_find_first;

// A record of records read by two keys, each read guarded, pinned and written to the corpus.
mod typed_nested_record;

// Four chains read through values that may be missing with `?.`, one of each link, pinned and written to the corpus.
mod typed_optional_chain;

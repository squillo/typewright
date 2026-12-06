//! The parse-only check: does a script parse? (`syntax::check::check(source, ScriptKind)`.)
//!
//! Compiled only with the `syntax` feature. It parses with `boa_parser` and stops: no `Context`, no
//! engine, nothing executes, so a consumer that only needs "does this parse" never links an engine.
//! The feature turns on Annex B in `boa_parser` and `boa_ast` (see the crate manifest), so a verdict
//! never depends on which other crates share the cargo invocation.
//!
//! One item per file: `check` (the function), `syntax_verdict` (the answer), `syntax_fault` and
//! `source_position` (why, and where, for a human), and the crate-private `fault_of` (the parser's error
//! as a fault).
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW placeholder: three dependency markers, no items. Owner: W0-C.
//! - 2026-10-23T20:50:00Z @AI(typewright-v1 P4): FILLED. The five leaves above are declared; the three
//!   `extern crate X as _;` markers are deleted, because `check` and `fault_of` now name each crate in a
//!   path (the placeholder's own instruction).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod check;
pub(crate) mod fault_of;
pub mod source_position;
pub mod syntax_fault;
pub mod syntax_verdict;

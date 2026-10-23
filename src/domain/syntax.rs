//! The parse-only check `syntax::check(source, ScriptKind) -> SyntaxVerdict` — PRE-DECLARED; owned by W0-C.
//!
//! Compiled only with the `syntax` feature. It parses with `boa_parser` and stops: no `Context`, no
//! engine, nothing executes, so a consumer that only needs "does this parse" never links an engine.
//! The feature turns on Annex B in `boa_parser` and `boa_ast` (see the crate manifest), so a verdict
//! never depends on which other crates share the cargo invocation.
//!
//! Until W0-C fills it, the three optional dependencies are marked used here (the house idiom
//! `extern crate X as _;`, because `unused_crate_dependencies` is per target). W0-C deletes each
//! marker in the change that first names the crate in a path.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(PRD-875 W0-A): NEW placeholder: three dependency markers, no items. Owner: W0-C.

extern crate boa_ast as _;
extern crate boa_interner as _;
extern crate boa_parser as _;

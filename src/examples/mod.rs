//! Worked examples of the typed layer, shared by the test suites.
//!
//! Each is a complete program: a specimen to read, a fixture whose printed bytes are pinned, and a
//! program the Boa harness (`harness/`) executes. The first three are built ONLY through
//! `domain::typed`; `es_module_pair` is built from the model's `ModuleItem` forms, because the typed
//! layer does not cover ES module structure yet. They live in the library, not in a test file, so the
//! byte pins and the behaviour vectors build the SAME program.
//!
//! Revision History
//! - 2026-10-23T15:44:08Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-23T15:55:51Z @AI(PRD-875-EXT P1): `primary_click_gate` added: the specimen that reaches `Ex::and` and `Ex::strict_eq`.
//! - 2026-10-23T19:05:00Z @AI(PRD-875-EXT P1): `es_module_pair` added (LAST-POSITION): a consumer and
//!   its two stub modules, built from `ModuleItem`s; the intro names the one exception to "typed only".

pub mod click_handler;
pub mod media_listeners;
pub mod primary_click_gate;

pub mod es_module_pair;

//! Worked examples of the typed layer, shared by the test suites.
//!
//! Each is a complete program built ONLY through `domain::typed`: a specimen to read, a fixture whose
//! printed bytes are pinned, and a program the Boa harness (`harness/`) executes against a DOM. They live
//! in the library, not in a test file, so the byte pins and the behaviour vectors build the SAME program.
//!
//! Revision History
//! - 2026-10-23T15:44:08Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-23T15:55:51Z @AI(PRD-875-EXT P1): `primary_click_gate` added: the specimen that reaches `Ex::and` and `Ex::strict_eq`.

pub mod click_handler;
pub mod media_listeners;
pub mod primary_click_gate;

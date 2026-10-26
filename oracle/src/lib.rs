//! typewright-oracle: independent checks of generated TypeScript/JavaScript pairs, through oxc.
//!
//! The generator (the `typewright` crate in this repository) prints a program twice: TypeScript, and the
//! JavaScript that is the same program with its types removed. Its own tests can only check that claim
//! with the generator's own logic. This crate checks it with a different implementation:
//!
//! 1. both texts parse with no error under the grammar the generator chose (`parse_clean`);
//! 2. oxc's TypeScript strip of the TypeScript prints exactly what oxc prints for the JavaScript
//!    (`check_pair`).
//!
//! It reads pairs from disk (`check_corpus`) and depends on nothing but oxc and html5ever (the HTML5
//! parser, for the typed HTML sink check: `check_html_corpus`), so it trusts nothing about
//! the generator and has no path dependency a neutral repository would have to rewrite.
//!
//! NOT CLAIMED. A pair that parses and erases consistently can still mean something other than what
//! the builder meant: lowering the parse back to the generator's model and comparing it (the rest of
//! the ladder's R3), the reference semantics (R5), the type check (R6) and real browsers (R7) are
//! other rungs. oxc is a second implementation of the language, not the language's specification, and
//! it is pre-1.0, so it is pinned exactly.
//!
//! PRD-875-EXT TW-5 (`PRDs/PRD-875-EXT-TYPEWRIGHT-...`).
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(PRD-875-EXT TW-5): NEW.
//! - 2026-10-23T14:20:00Z @AI(PRD-875-EXT TW-1): the doc names the generator by its real name,
//!   `typewright` (it still said `squillo_tsgen, becoming typewright` after the rename).
//! - 2026-10-24T22:25:00Z @AI(PRD-875-EXT P1): html5ever (with its rcdom tree builder) joins oxc as the
//!   second dependency, for `check_html_corpus`: nothing the generator accepted as trusted HTML parses with a
//!   foreign-content script. `foreign_script` and `hex_lines` are its two leaves.

pub mod check_digest;
pub mod check_html_corpus;
pub mod check_pair;
pub mod corpus;
pub mod describe;
pub mod digest;
pub mod digest_file;
pub mod erase;
pub mod fold_empty_imports;
pub mod foreign_script;
pub mod hex_lines;
pub mod language;
pub mod normalise;
pub mod oracle_error;
pub mod parse_clean;
pub mod source_kind;

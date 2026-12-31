//! typewright-oracle: independent checks of generated TypeScript/JavaScript pairs, through oxc.
//!
//! The generator (the `typewright` crate in this repository) prints a program twice: TypeScript, and the
//! JavaScript that is the same program with its types removed. Its own tests can only check that claim
//! with the generator's own logic. This crate checks it with a different implementation:
//!
//! 1. both texts parse with no error under the grammar the generator chose (`parse_clean`);
//! 2. oxc's TypeScript strip of the TypeScript prints exactly what oxc prints for the JavaScript
//!    (`check_pair`);
//! 3. oxc's structural digest of each printed text equals the digest the generator wrote for the model it
//!    printed from (`check_digest`, read from the pair's `.digest` file), so a printer that drops, adds or
//!    rearranges something the grammar covers is caught even when the text still parses and erases;
//! 4. neither printed text holds an HTML script-data hazard (`</script`, `<!--` or `<script`, in any ASCII case) or
//!    a U+2028 or U+2029 raw (`check_raw_text`): the first three read cooked values, so they cannot see how a
//!    value was spelled.
//!
//! It reads pairs from disk (`read_corpus`, the one reader, whose map `check_corpus` takes) and depends on nothing
//! but oxc and html5ever (the HTML5 parser, for the typed HTML sink check: `check_html_corpus`), so it trusts
//! nothing about the generator and has no path dependency a neutral repository would have to rewrite.
//!
//! It also reads each printed Svelte component (`check_svelte_corpus`, `read_component`): its own splitter takes
//! out each `{...}`, html5ever parses the markup, and oxc parses the instance script and each expression; the
//! reading's digest must equal the generator's digest of the component's model. THAT READING IS NOT SVELTE'S
//! PARSER. It covers the subset the generator prints, and it does not claim what Svelte would compile.
//!
//! NOT CLAIMED. The digest covers the grammar it names and nothing else, and a pair that passes all four
//! checks can still behave differently from what the builder meant: the reference semantics (R5), the type
//! check (R6) and real browsers (R7) are other rungs. oxc is a second implementation of the language, not
//! the language's specification, and it is pre-1.0, so it is pinned exactly.
//!
//! typewright-v1 TW-5 (`PRDs/typewright-v1-TYPEWRIGHT-...`).
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-10-23T14:20:00Z @AI(typewright-v1 TW-1): the doc names the generator by its real name,
//!   `typewright` (it still said `the predecessor generator, becoming typewright` after the rename).
//! - 2026-10-24T22:25:00Z @AI(typewright-v1 P1): html5ever (with its rcdom tree builder) joins oxc as the
//!   second dependency, for `check_html_corpus`: nothing the generator accepted as trusted HTML parses with a
//!   foreign-content script. `foreign_script` and `hex_lines` are its two leaves.
//! - 2026-11-15T00:04:00Z @AI(typewright-v1 audit): the doc lists the third check, `check_digest` (the R3 lowering
//!   check, in the crate since P2), and no longer says R3 is another rung; `#![forbid(unsafe_code)]`, as the
//!   generator and the harness already carry.
//! - 2026-11-15T01:40:00Z @AI(typewright-v1 TW-11 S1): `comment_text`, the read-back of a printed comment for the digest.
//! - 2026-11-16T02:00:00Z @AI(typewright-v1 A2 step E): `reserved_names`, the scan that refuses a shipped pair naming a test-host capability.
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): `split_markup`, `markup_expression`, `read_component` and `check_svelte_corpus`, the reading of a printed Svelte component (html5ever for the markup, oxc for the script and each expression; NOT Svelte's parser).
//! - 2026-11-19T23:35:00Z @AI(typewright-v1, Svelte imports, on the owner's ruling "Typed imports field"): `check_instance_script`, appended last: a component's instance scripts compared as Svelte reads them (the strip's own `export {};` marker folded when the TypeScript writes no export).
//! - 2026-11-27T21:17:15Z @AI(typewright-v1, the security landing, on the owner's ruling "One reductive landing first"): `check_raw_text`, appended last: the fourth check, a scan of each printed text for a raw script-data hazard or line separator; the doc lists it.
//! - 2026-11-29T19:36:41Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): name the structural digest modes.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): `checkout_temp_dir`, the folder in the system temp dir for this checkout's unit-test scratch, appended last, test builds only.
//! - 2026-12-03T23:20:37Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Check generated record decoders independently.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:16:18Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): `read_corpus`, the one reader of a corpus directory, appended last; `checkout_temp_dir` is gone, since no test writes a scratch tree any more.

#![forbid(unsafe_code)]

pub mod check_digest;
pub mod check_html_corpus;
pub mod check_pair;
pub mod check_svelte_corpus;
pub mod comment_text;
pub mod corpus;
pub mod describe;
pub mod digest;
pub mod digest_file;
pub mod erase;
pub mod fold_empty_imports;
pub mod foreign_script;
pub mod hex_lines;
pub mod language;
pub mod markup_expression;
pub mod normalise;
pub mod oracle_error;
pub mod parse_clean;
pub mod read_component;
pub mod reserved_names;
pub mod source_kind;
pub mod split_markup;

// typewright-v1, Svelte imports (2026-11-19), appended last.
pub mod check_instance_script;

// typewright-v1, the security landing (<STAMP-DATE>), appended last.
pub mod check_raw_text;

// Type slots included in a structural digest.
mod digest_mode;

// Check record decoder bodies against local interfaces.
mod decoder_agreement;

// The one reader of a corpus directory, whose map the corpus checks take (0.2.0, no scratch trees), appended last.
pub mod read_corpus;

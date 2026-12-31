//! The structural digest's own proof: it is spelled by the grammar, it is required, and it can FAIL.
//!
//! The digest check (`check_digest`) compares oxc's digest of the PRINTED text with the generator's digest
//! of its MODEL. This file holds what a check that can fail owes:
//!
//! 1. the corpus contract: a pair with no `.digest` is refused (never skipped), as is a `.digest` with no
//!    pair and a malformed digest file; a wrong model digest is a `DigestMismatch` naming the projection;
//! 2. `the_digest_of_each_node_kind_follows_the_grammar`: for every node kind the grammar covers, a small
//!    program whose digest is written here BY HAND from the grammar (the oracle's walker is not trusted to
//!    define it), then a ONE-TOKEN TAMPER of that program that still parses and must digest DIFFERENTLY.
//!    The tampers include the printer-bug classes the check exists for: a dropped parenthesis changing
//!    precedence, a statement-head object literal read as a block, and an `else` that became `else if`.
//!
//! The program texts are test DATA for a parser-oracle: it must be shown the exact text, so they are
//! literal. Nothing here is ever evaluated.
//!
//! typewright-v1 P2.
//!
//! Revision History
//! - 2026-10-23T23:15:00Z @AI(typewright-v1 P2): NEW.
//! - 2026-10-24T22:35:00Z @AI(typewright-v1 P1): the dependency marker for html5ever and its tree builder (the
//!   library now uses them); no test changed.
//! - 2026-11-01T15:18:05Z @AI(typewright-v1 P11 step A1): four rows for the conditional expression (plain, a conditional as the test, a chain
//!   in the alternate, an annotated arrow in the consequent), each with its hand-derived digest and a one-token tamper;
//!   no existing row changed.
//! - 2026-11-08T20:59:44Z @AI(typewright-v1 W6 landing lane E): eighteen rows for the construct (arguments, none, a call or a member of a call as the callee, a member path, a construct in the chain, a loose
//!   callee, one under TypeScript), the array (empty, nested, assignment-level items) and `>` (plain, right-nested, against `+` and `===`), each with its hand-derived digest and a one-token
//!   tamper; one test marks what the new nodes' grammar does not cover; no existing row or test changed.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): nine comment rows: each printed shape, the decoded escapes, a comment where it sits (between statements, after the last, inside a nested block), and the two unsupported forms.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): seven comparison rows, three of them the measured evidence: `a < b > (c)` is a call with type arguments in TypeScript and two comparisons in JavaScript.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): six function-declaration rows, three of them forms outside the grammar.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): on the owner's permission (2026-11-15), the async-arrow and async-declaration rows expect the new words in place of `(unsupported ...)`; three new rows (an async arrow against the plain one, `await` over a member, an async generator outside the grammar).
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): five rows: a default import, a namespace import, a default import mixed with named ones (unsupported), a default export of an expression, and a default export of a function declaration (unsupported).
//! - 2026-11-16T02:00:00Z @AI(typewright-v1 A2 step E): two tests for the `.shipped` marker: a shipped pair naming a reserved name is refused (with three controls), and a marker that lists nothing or marks no pair is refused.
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): four template rows. The existing row for a template with no hole keeps its value.
//! - 2026-11-17T17:00:00Z @AI(typewright-v1 TW-11 L5): the coalesce row expects the new word (the owner's permission, 2026-11-17); one new row.
//! - 2026-11-17T18:00:00Z @AI(typewright-v1 TW-11 L5): four optional-chain rows; each tamper moves the end of the chain or removes the link.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): five rows for negation, `**` and `in`; each tamper is the spelling a wrong printer would write.
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): four `switch` rows: cases and a default, a default first, a case body that is not a block, an empty switch.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): six type rows: `any`, a function type, a function type grouped in a union, an object type, and the two marked forms (a readonly member, an optional parameter).
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): three `as` rows: an assertion, one ending a chain, one of a sum under a product.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): eight class rows: fields, a constructor and a method reading `this`; a derived constructor calling `super`; members named like modifiers; a grouped base; a typed class; and the marked forms (a getter, a readonly field, `implements`).
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): one `NodeListOf` row, in a union.
//! - 2026-11-18T03:20:00Z @AI(typewright-v1 TW-11 L8): one `export class` row.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): on the owner's permission (2026-11-18), the optional-call row expects `(optcall ...)` in place of `(unsupported optional-call)`; two optional-call rows; one optional-index row keeps a still-unsupported link of the family marked.
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): on the owner's permission (2026-11-18), the three spread rows of the two marker tests expect `(spread (name a))` in place of `(unsupported spread-argument)` and `(unsupported spread-element)`; an object-spread row keeps `(unsupported spread-property)` marked; four spread rows.
//! - 2026-11-18T12:55:00Z @AI(typewright-v1 TW-11 L10, on the owner's ruling (2026-11-18, "One neutral word")): two rows re-pinned from `(ty dom NAME)` to `(ty name NAME)`; nothing else changed.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types): rows for a named type, a generic, a nested generic and a two-argument `Promise`.
//! - 2026-11-18T13:22:00Z @AI(typewright-v1 TW-11 L9, type imports): rows for a type import, an empty type import, a per-name `type` modifier (unsupported), a last export marker read as nothing, a type-only export marker (unsupported), and an export marker beside an import (unsupported).
//! - 2026-11-18T13:32:00Z @AI(typewright-v1 TW-11 L8, destructuring): the destructuring marker row changed on the owner's permission (2026-11-18, "Yes, each as it lands"): `const { a } = b;` is in the grammar; a destructured parameter, a computed key and a rest that is a pattern keep the family marked; three digest rows.
//! - 2026-11-18T19:49:13Z @AI(typewright-v1 TW-11, Trusted Types): three ambient rows: `declare var` in a classic script, `declare global { var ... }` in a module, and an ambient var with no type (marked); each tamper is `var` made `let` or the type added.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): two rows: a computed member with a run-time key, `(index (name a) (name i))`, tampered to another key; and `undefined` read as a name, tampered to `null`. On the owner's permission ("Yes, each as it lands"), the marker row "a computed member" (`a[b]()`, `(unsupported expression)`) becomes "an optional computed member" (`a?.[b]()`, `(unsupported optional-index)`): the run-time key is in the grammar now, and the row keeps the family's still-unsupported link marked, as the optional-call row did.
//! - 2026-11-19T04:14:24Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): eight module rows: an exported interface and an exported type alias, and six forms outside the grammar (`extends`, a type parameter on either, `declare` on either, a method signature).
//! - 2026-11-19T04:44:06Z @AI(typewright-v1, literal types, for the a consumer lane's ports): three rows: a string literal type, a boolean literal type, and a number literal type outside the grammar.
//! - 2026-11-20T15:55:39Z @AI(typewright-v1 TW-10 E6, on the owner's rulings "Marker file" and "New audited writer"): two tests for the `.environment` marker: a labelled pair passes, and a marker with no pair, an empty one, a blank one and one naming two lines are refused.
//! - 2026-11-26T13:36:19Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "New TsReadonlyArray<T>" and "Reserve and re-pin"): five type rows, appended last: a readonly array, one of a union, an array of readonly arrays, `readonly` before a tuple, and `ReadonlyArray<string>`.
//! - 2026-11-28T20:32:08Z @AI(typewright-v1 iteration landing I1, on the owner's rulings "Expression body when it can" and "Re-pin + async row"): the expression-bodied arrow row now reads `(valuearrow (params) (num 0x3ff0000000000000))`; a row, appended last, keeps `(unsupported expression-bodied-arrow)` for an async one.
//! - 2026-11-28T21:07:28Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): pin supported L8 forms and the nearest unsupported forms independently.
//! - 2026-11-28T22:25:06Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Re-pin the row"): the row "an object spread" is re-pinned from `(unsupported spread-property)` to `(spread (name a))`, since the oracle now reads an object spread with its operand.
//! - 2026-11-28T22:23:51Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): pin the async expression form and remaining unsupported expression bodies.
//! - 2026-11-28T23:59:24Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Re-pin the row"): the row "an async arrow with an expression body" is re-pinned from `(unsupported expression-bodied-arrow)` to `(asyncvaluearrow (params) (num 0x3ff0000000000000))`, since a plain async expression body is now its own model node.
//! - 2026-11-29T21:52:21Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): two tests, last, pin the `.layer` marker as the `.environment` marker's tests pin it: a well-formed label (alone, without its line break, or beside an environment label) passes, and an empty, blank, two-line or orphan label is a `Corpus` refusal naming the marker.
//! - 2026-12-05T02:40:16Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): a dynamic import digests its specifier, and one with import options stays marked; the test, appended last.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): a regular-expression literal digests as its pattern text and flags; the test, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): a dynamic import of a computed specifier (a sum, a conditional, an encoded hazard string) digests the specifier expression; the test, appended last.
//! - 2026-12-10T02:55:40Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): four type rows, appended last: a qualified type name (`chrome.runtime.Port`, `a.B`, `a.b.C`) is `(ty qualified NAME NAME+)`, and one with type arguments is outside the grammar.
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): the white-space literals `/\s+/g` and `/\s+/` digest their escaped pattern and their flags, none for the second, and a call's regex argument digests in place; the test, appended last.
//! - 2026-12-22T03:50:18Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): seven type rows, appended last: an import type with one name (`import('./bindings/Page').Page`), as an alias and as an annotation, is `(ty import STR NAME)` and not a qualified name; one with type arguments, import options, a dotted name or no name is outside the grammar.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): five type rows, appended last: a type query of one name (`typeof globalThis`, `typeof AbortSignal`, as a union member and as an array element) is `(ty typeof NAME)`, and a qualified one, or one with type arguments, is outside the grammar.
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index (ICONS ask 2), on the owner's standing permission for these rows "Yes, each as it lands" (2026-11-18)): the two rows "an optional index is outside the grammar" become "an optional index is a link of its chain" and "an optional index with a quoted key is a link of its chain", expecting `(optindex (name a) (str "b"))` and `(optindex (name a) (str "b-c"))` inside the chain (the second keeps its tamper, the index without `?.`); the marker row "an optional computed member" is in the grammar, `(chain (call (optindex (name a) (name b))))`.

// The oracle's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` (`warn`) quiet for this test target.
extern crate html5ever as _;
extern crate markup5ever_rcdom as _;
extern crate oxc as _;
extern crate thiserror as _;

/// A fresh empty directory under the target's scratch space.
fn scratch(name: &str) -> std::io::Result<std::path::PathBuf> {
  let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
  if directory.exists() {
    std::fs::remove_dir_all(&directory)?;
  }
  std::fs::create_dir_all(&directory)?;
  std::result::Result::Ok(directory)
}

const PROGRAM: &str = "(function () {\n  const a = 1;\n})();\n";
const DIGEST: &str = "ts (program (iife (const (bind a) (num 0x3ff0000000000000))))\njs (program (iife (const (bind a) (num 0x3ff0000000000000))))\n";

/// The refusal a corpus directory ends in.
fn refusal(
  directory: &std::path::Path,
) -> std::result::Result<typewright_oracle::oracle_error::OracleError, std::string::String> {
  match typewright_oracle::corpus::check_corpus(directory) {
    std::result::Result::Err(error) => std::result::Result::Ok(error),
    std::result::Result::Ok(count) => {
      std::result::Result::Err(std::format!("expected a refusal, {count} pair(s) passed"))
    }
  }
}

#[test]
fn a_pair_with_no_digest_is_refused_not_skipped() -> std::result::Result<(), std::string::String> {
  // Test: a `.ts` and `.js` with no `.digest` beside them is a `Corpus` refusal naming the digest.
  // Justification: a pair with no model digest verifies nothing about the tree; if it were skipped, a
  // generator that stopped writing digests would make the whole check pass on nothing.
  let directory = scratch("digest-missing").map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.ts"), PROGRAM).map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.js"), PROGRAM).map_err(|e| e.to_string())?;
  match refusal(&directory)? {
    typewright_oracle::oracle_error::OracleError::Corpus { reason, .. } => {
      std::assert!(reason.contains(".digest"), "{reason}");
    }
    other => std::panic!("expected Corpus, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_digest_with_no_pair_is_refused() -> std::result::Result<(), std::string::String> {
  // Test: a `.digest` whose `.ts` is absent is a `Corpus` refusal.
  // Justification: a leftover digest of a pair that is gone is a stale file; the corpus must be exactly
  // what the generator just wrote.
  let directory = scratch("digest-stray").map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.ts"), PROGRAM).map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.js"), PROGRAM).map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.digest"), DIGEST).map_err(|e| e.to_string())?;
  std::fs::write(directory.join("gone.classic.digest"), DIGEST).map_err(|e| e.to_string())?;
  match refusal(&directory)? {
    typewright_oracle::oracle_error::OracleError::Corpus { file, reason } => {
      std::assert!(file.ends_with("gone.classic.digest"), "{file}");
      std::assert!(reason.contains("no .ts"), "{reason}");
    }
    other => std::panic!("expected Corpus, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_matching_digest_passes() -> std::result::Result<(), std::string::String> {
  // Test: the control for the refusals: a pair with a correct digest is counted.
  // Justification: the refusals above mean nothing if a correct corpus is refused too.
  let directory = scratch("digest-good").map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.ts"), PROGRAM).map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.js"), PROGRAM).map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.digest"), DIGEST).map_err(|e| e.to_string())?;
  let verdict = typewright_oracle::corpus::check_corpus(&directory);
  std::assert!(
    std::matches!(verdict, std::result::Result::Ok(1)),
    "{verdict:?}"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_wrong_model_digest_is_a_mismatch_naming_the_projection() {
  // Test: changing the JavaScript line, then the TypeScript line, of an otherwise right digest is a
  // `DigestMismatch` for THAT projection, with the byte where the digests first differ.
  // Justification: the failure must say which projection's tree differs and where, or it cannot be acted on.
  let check = |digest: &str| {
    typewright_oracle::check_digest::check_digest(
      PROGRAM,
      PROGRAM,
      typewright_oracle::source_kind::SourceKind::Classic,
      digest,
    )
  };
  std::assert!(check(DIGEST).is_ok());
  let wrong_js = DIGEST.replace(
    "js (program (iife (const (bind a) (num 0x3ff0",
    "js (program (iife (let (bind a) (num 0x3ff0",
  );
  match check(&wrong_js) {
    std::result::Result::Err(typewright_oracle::oracle_error::OracleError::DigestMismatch {
      language,
      first_difference,
      ..
    }) => {
      std::assert_eq!(language, typewright_oracle::language::Language::JavaScript);
      std::assert_eq!(first_difference, "(program (iife (".len());
    }
    other => std::panic!("expected a JavaScript DigestMismatch, got {other:?}"),
  }
  let wrong_ts = DIGEST.replace("ts (program (iife (const", "ts (program (iife (expr");
  match check(&wrong_ts) {
    std::result::Result::Err(typewright_oracle::oracle_error::OracleError::DigestMismatch {
      language,
      ..
    }) => std::assert_eq!(language, typewright_oracle::language::Language::TypeScript),
    other => std::panic!("expected a TypeScript DigestMismatch, got {other:?}"),
  }
}

#[test]
fn a_malformed_digest_file_is_refused_by_name() {
  // Test: no trailing newline, a swapped or mislabelled line, a third line, and an empty file are each
  // `DigestFormat`.
  // Justification: a digest the oracle half-understood would compare something other than the model.
  for (label, text) in [
    ("no trailing newline", "ts (a)\njs (b)"),
    ("lines swapped", "js (b)\nts (a)\n"),
    ("first line mislabelled", "tsx (a)\njs (b)\n"),
    ("second line mislabelled", "ts (a)\nJS (b)\n"),
    ("a third line", "ts (a)\njs (b)\nts (c)\n"),
    ("one line only", "ts (a)\n"),
    ("empty", ""),
  ] {
    std::assert!(
      std::matches!(
        typewright_oracle::digest_file::digest_file(text),
        std::result::Result::Err(typewright_oracle::oracle_error::OracleError::DigestFormat { .. })
      ),
      "{label}"
    );
  }
  std::assert_eq!(
    typewright_oracle::digest_file::digest_file("ts (a)\njs (b)\n").ok(),
    std::option::Option::Some((
      std::string::String::from("(a)"),
      std::string::String::from("(b)")
    ))
  );
}

/// One node kind: a program, the digest the GRAMMAR gives it, and a one-token tamper.
struct Row {
  label: &'static str,
  language: typewright_oracle::language::Language,
  kind: typewright_oracle::source_kind::SourceKind,
  /// The whole program text.
  text: std::string::String,
  /// The whole program's digest, written by hand.
  expected: std::string::String,
  /// The substring the tamper replaces (it must occur exactly once).
  from: &'static str,
  /// What it is replaced with; the result must still parse.
  to: &'static str,
}

/// A classic JavaScript row: `statement` inside the house IIFE, digest `(program (iife INNER))`.
fn js(
  label: &'static str,
  statement: &str,
  inner: &str,
  from: &'static str,
  to: &'static str,
) -> Row {
  Row {
    label,
    language: typewright_oracle::language::Language::JavaScript,
    kind: typewright_oracle::source_kind::SourceKind::Classic,
    text: std::format!("(function () {{\n  {statement}\n}})();\n"),
    expected: std::format!("(program (iife {inner}))"),
    from,
    to,
  }
}

/// A classic TypeScript row, as `js` but read with types.
fn ts(
  label: &'static str,
  statement: &str,
  inner: &str,
  from: &'static str,
  to: &'static str,
) -> Row {
  Row {
    language: typewright_oracle::language::Language::TypeScript,
    ..js(label, statement, inner, from, to)
  }
}

/// A module row: the program text is the items themselves, digest `(program ITEMS)`.
fn module(
  label: &'static str,
  items: &str,
  digest: &str,
  from: &'static str,
  to: &'static str,
) -> Row {
  Row {
    label,
    language: typewright_oracle::language::Language::JavaScript,
    kind: typewright_oracle::source_kind::SourceKind::Module,
    text: std::format!("{items}\n"),
    expected: if digest.is_empty() {
      std::string::String::from("(program)")
    } else {
      std::format!("(program {digest})")
    },
    from,
    to,
  }
}

/// Every node kind the grammar covers, with its hand-derived digest and a one-token tamper.
fn rows() -> std::vec::Vec<Row> {
  let one = "(num 0x3ff0000000000000)";
  let one_and_a_half = "(num 0x3ff8000000000000)";
  std::vec![
    js(
      "string",
      "x('a');",
      "(expr (call (name x) (str \"a\")))",
      "'a'",
      "'b'"
    ),
    js(
      "string with a double quote",
      "x('a\"b');",
      "(expr (call (name x) (str \"a\\\"b\")))",
      "\"",
      "-"
    ),
    js(
      "string escapes",
      "x('it\\'s \\\\ \\u2028');",
      "(expr (call (name x) (str \"it's \\\\ \\u{2028}\")))",
      "\\u2028",
      "\\u2029"
    ),
    js(
      "string with a control character",
      "x('a\\nb');",
      "(expr (call (name x) (str \"a\\u{a}b\")))",
      "\\n",
      "\\t"
    ),
    js(
      "number",
      "x(1.5);",
      &std::format!("(expr (call (name x) {one_and_a_half}))"),
      "1.5",
      "2.5"
    ),
    js(
      "zero is not negative zero",
      "x(0);",
      "(expr (call (name x) (num 0x0000000000000000)))",
      "(0)",
      "(-0)"
    ),
    js(
      "negative number",
      "x(-1.5);",
      "(expr (call (name x) (num 0xbff8000000000000)))",
      "-1.5",
      "1.5"
    ),
    js(
      "NaN",
      "x(NaN);",
      "(expr (call (name x) (num NaN)))",
      "NaN",
      "Infinity"
    ),
    js(
      "Infinity",
      "x(Infinity);",
      "(expr (call (name x) (num 0x7ff0000000000000)))",
      "(Infinity)",
      "(-Infinity)"
    ),
    js(
      "negative Infinity",
      "x(-Infinity);",
      "(expr (call (name x) (num 0xfff0000000000000)))",
      "-Infinity",
      "Infinity"
    ),
    js(
      "true",
      "x(true);",
      "(expr (call (name x) (bool true)))",
      "true",
      "false"
    ),
    js(
      "false",
      "x(false);",
      "(expr (call (name x) (bool false)))",
      "false",
      "true"
    ),
    js(
      "null",
      "x(null);",
      "(expr (call (name x) (null)))",
      "null",
      "true"
    ),
    js(
      "name",
      "x(a);",
      "(expr (call (name x) (name a)))",
      "(a)",
      "(b)"
    ),
    js(
      "member chain",
      "a.b.c();",
      "(expr (call (member (member (name a) b) c)))",
      "a.b.c",
      "a.c.b"
    ),
    js(
      "argument order",
      "f(a, b);",
      "(expr (call (name f) (name a) (name b)))",
      "f(a, b)",
      "f(b, a)"
    ),
    js(
      "strict equality",
      "x(a === b);",
      "(expr (call (name x) (binary eq (name a) (name b))))",
      "===",
      "!=="
    ),
    js(
      "strict inequality",
      "x(a !== b);",
      "(expr (call (name x) (binary ne (name a) (name b))))",
      "!==",
      "==="
    ),
    js(
      "addition",
      "x(a + b);",
      "(expr (call (name x) (binary add (name a) (name b))))",
      "+",
      "*"
    ),
    js(
      "instanceof",
      "x(a instanceof B);",
      "(expr (call (name x) (binary instanceof (name a) (name B))))",
      "instanceof",
      "in"
    ),
    js(
      "and",
      "x(a && b);",
      "(expr (call (name x) (binary and (name a) (name b))))",
      "&&",
      "||"
    ),
    js(
      "or",
      "x(a || b);",
      "(expr (call (name x) (binary or (name a) (name b))))",
      "||",
      "&&"
    ),
    js(
      "not",
      "x(!a);",
      "(expr (call (name x) (unary not (name a))))",
      "!a",
      "typeof a"
    ),
    js(
      "typeof",
      "x(typeof a);",
      "(expr (call (name x) (unary typeof (name a))))",
      "typeof a",
      "!a"
    ),
    js(
      "PRECEDENCE: a dropped parenthesis around an or",
      "x(a && (b || c));",
      "(expr (call (name x) (binary and (name a) (binary or (name b) (name c)))))",
      "(b || c)",
      "b || c"
    ),
    js(
      "PRECEDENCE: a dropped parenthesis around an equality",
      "x(a + (b === c));",
      "(expr (call (name x) (binary add (name a) (binary eq (name b) (name c)))))",
      "(b === c)",
      "b === c"
    ),
    js(
      "PRECEDENCE: a dropped parenthesis after a not",
      "x(!(a instanceof B));",
      "(expr (call (name x) (unary not (binary instanceof (name a) (name B)))))",
      "!(a instanceof B)",
      "!a instanceof B"
    ),
    js(
      "object",
      "x({ k: 1.5, 'a-b': null });",
      &std::format!(
        "(expr (call (name x) (object (entry \"k\" {one_and_a_half}) (entry \"a-b\" (null)))))"
      ),
      "k: 1.5",
      "j: 1.5"
    ),
    js(
      "object entry order",
      "x({ k: 1, j: 2 });",
      "(expr (call (name x) (object (entry \"k\" (num 0x3ff0000000000000)) (entry \"j\" (num 0x4000000000000000)))))",
      "{ k: 1, j: 2 }",
      "{ j: 2, k: 1 }"
    ),
    js(
      "STATEMENT HEAD: an object literal read as a block",
      "({ a: 1 });",
      &std::format!("(expr (object (entry \"a\" {one})))"),
      "({ a: 1 });",
      "{ a: 1 };"
    ),
    js(
      "member assignment",
      "a.b = c;",
      "(expr (assign (member (name a) b) (name c)))",
      "= c",
      "= d"
    ),
    js(
      "name assignment",
      "a = 1;",
      &std::format!("(expr (assign (name a) {one}))"),
      "a = 1",
      "a += 1"
    ),
    js(
      "const",
      "const a = 1;",
      &std::format!("(const (bind a) {one})"),
      "const",
      "let"
    ),
    js(
      "let with no initializer",
      "let a;",
      "(let (bind a))",
      "let a;",
      "let a = 1;"
    ),
    js(
      "return with a value",
      "return a;",
      "(return (name a))",
      "return a",
      "return b"
    ),
    js(
      "return with none",
      "return;",
      "(return)",
      "return;",
      "return 1;"
    ),
    js("block", "{ a; }", "(block (expr (name a)))", "{ a; }", "a;"),
    js(
      "if with else",
      "if (a) { b; } else { c; }",
      "(if (name a) (then (expr (name b))) (else (expr (name c))))",
      "else {",
      "else if (d) {"
    ),
    js(
      "if with an empty else",
      "if (a) { b; } else {}",
      "(if (name a) (then (expr (name b))) (else))",
      "else {}",
      "else { c; }"
    ),
    js(
      "if with no else",
      "if (a) { b; }",
      "(if (name a) (then (expr (name b))))",
      "{ b; }",
      "{ b; } else {}"
    ),
    js(
      "arrow with a parameter",
      "x((p) => { return p; });",
      "(expr (call (name x) (arrow (params (bind p)) (body (return (name p))))))",
      "(p) =>",
      "(q) =>"
    ),
    js(
      "arrow body",
      "x(() => { return; });",
      "(expr (call (name x) (arrow (params) (body (return)))))",
      "return;",
      ""
    ),
    ts(
      "TypeScript annotations",
      "x((e: Event): void => { return; });",
      "(expr (call (name x) (arrow (params (bind e (ty name Event))) (returns (ty void)) (body (return)))))",
      ": void",
      ": null"
    ),
    ts(
      "TypeScript binding type",
      "const n: number = 1;",
      &std::format!("(const (bind n (ty number)) {one})"),
      ": number",
      ": string"
    ),
    ts(
      "TypeScript union is flat",
      "let u: number | (string | boolean);",
      "(let (bind u (ty union (ty number) (ty string) (ty boolean))))",
      "boolean",
      "null"
    ),
    ts(
      "the two keyword types",
      "let u: undefined | unknown;",
      "(let (bind u (ty union (ty undefined) (ty unknown))))",
      "unknown",
      "undefined"
    ),
    ts(
      "an array of a union keeps its group",
      "let u: (string | null)[];",
      "(let (bind u (ty array (ty union (ty string) (ty null)))))",
      "(string | null)[]",
      "string | null[]"
    ),
    ts(
      "a promise",
      "let u: Promise<void>;",
      "(let (bind u (ty promise (ty void))))",
      "Promise<void>",
      "Promise<null>"
    ),
    ts(
      "a record read by string keys",
      "let u: Record<string, number[]>;",
      "(let (bind u (ty record (ty array (ty number)))))",
      "number[]",
      "number"
    ),
    ts(
      "a record with another key type is outside the grammar",
      "let u: Record<number, string>;",
      "(let (bind u (unsupported type-reference)))",
      "Record<number",
      "Record<string"
    ),
    ts(
      "another generic reference is outside the grammar",
      "let u: Array<string>;",
      "(let (bind u (unsupported type-reference)))",
      "Array<string>",
      "string[]"
    ),
    ts(
      "any",
      "let u: any;",
      "(let (bind u (ty any)))",
      "any",
      "unknown"
    ),
    ts(
      "a function type",
      "let u: (a: string) => void;",
      "(let (bind u (ty fn (params (bind a (ty string))) (returns (ty void)))))",
      "=> void",
      "=> null"
    ),
    ts(
      "a function type grouped in a union is a union member",
      "let u: (() => void) | null;",
      "(let (bind u (ty union (ty fn (params) (returns (ty void))) (ty null))))",
      "(() => void) | null",
      "() => void | null"
    ),
    ts(
      "an object type with a required and an optional member",
      "let u: { a: string; b?: number };",
      "(let (bind u (ty object (prop a (ty string)) (opt b (ty number)))))",
      "b?:",
      "b:"
    ),
    ts(
      "a string literal type",
      "let u: 'a';",
      "(let (bind u (ty literal \"a\")))",
      "'a'",
      "'b'"
    ),
    ts(
      "a boolean literal type",
      "let u: true;",
      "(let (bind u (ty literal true)))",
      "true",
      "false"
    ),
    ts(
      "a number literal type is outside the grammar",
      "let u: 1;",
      "(let (bind u (unsupported literal-type)))",
      "1",
      "'1'"
    ),
    ts(
      "a readonly member is outside the grammar",
      "let u: { readonly a: string };",
      "(let (bind u (ty object (unsupported type-member))))",
      "readonly a",
      "a"
    ),
    js(
      "an object pattern with a rename, a default and a rest",
      "const { a, b: c, d = 1, ...e } = f;",
      "(const (destructure (object (prop a (bind a)) (prop b (bind c)) (prop d (bind d) (default (num 0x3ff0000000000000))) (rest e))) (name f))",
      "b: c",
      "b: g"
    ),
    js(
      "an array pattern with holes, nesting and a rest",
      "let [, a, , [b], { c }, ...d] = e;",
      "(let (destructure (array (hole) (elem (bind a)) (hole) (elem (array (elem (bind b)))) (elem (object (prop c (bind c)))) (rest d))) (name e))",
      ", a, ,",
      ", a,"
    ),
    ts(
      "a pattern with an annotation",
      "const { a }: { a: string } = b;",
      "(const (destructure (object (prop a (bind a))) (ty object (prop a (ty string)))) (name b))",
      "a: string",
      "a: number"
    ),
    ts(
      "a named type",
      "let u: Point | null;",
      "(let (bind u (ty union (ty name Point) (ty null))))",
      "Point",
      "Spot"
    ),
    ts(
      "a generic type keeps its arguments in order",
      "let u: Map<string, Point>;",
      "(let (bind u (ty generic Map (ty string) (ty name Point))))",
      "string, Point",
      "Point, string"
    ),
    ts(
      "a generic type holds a generic",
      "let u: Box<Map<string, number>>;",
      "(let (bind u (ty generic Box (ty generic Map (ty string) (ty number)))))",
      "Box<Map",
      "Box<Set"
    ),
    ts(
      "a promise with two arguments is outside the grammar",
      "let u: Promise<string, number>;",
      "(let (bind u (unsupported type-reference)))",
      "Promise<string",
      "Promises<string"
    ),
    ts(
      "a node list type",
      "let u: NodeListOf<HTMLElement> | null;",
      "(let (bind u (ty union (ty nodelist (ty name HTMLElement)) (ty null))))",
      "NodeListOf<HTMLElement>",
      "NodeListOf<Element>"
    ),
    ts(
      "a function type with an optional parameter is outside the grammar",
      "let u: (a?: string) => void;",
      "(let (bind u (unsupported function-type-form)))",
      "a?:",
      "a:"
    ),
    ts(
      "an assertion",
      "x(a as string);",
      "(expr (call (name x) (as (name a) (ty string))))",
      "as string",
      "as number"
    ),
    ts(
      "an assertion ends an optional chain",
      "x((a?.b as string).c);",
      "(expr (call (name x) (member (as (chain (optmember (name a) b)) (ty string)) c)))",
      "(a?.b as string).c",
      "a?.b.c"
    ),
    ts(
      "an assertion of a sum keeps its group under a product",
      "x((a + b as number) * 2);",
      "(expr (call (name x) (binary mul (as (binary add (name a) (name b)) (ty number)) (num 0x4000000000000000))))",
      "(a + b as number) * 2",
      "a + (b as number) * 2"
    ),
    js(
      "a class with a field, a constructor and a method",
      "class A { x = 1; constructor(p) { this.x = p; } m() { return this.x; } }",
      "(class A (field x (init (num 0x3ff0000000000000))) (constructor (params (bind p)) (body (expr (assign (member (this) x) (name p))))) (method m (params) (body (return (member (this) x)))))",
      "x = 1",
      "x = 2"
    ),
    js(
      "a derived class calls super first",
      "class A extends B { constructor(p) { super(p, 1); } }",
      "(class A (extends (name B)) (constructor (params (bind p)) (body (expr (super (name p) (num 0x3ff0000000000000))))))",
      "super(p, 1)",
      "super(p)"
    ),
    js(
      "members named like modifiers",
      "class A { static; static static = 2; static async get() {} async() {} }",
      "(class A (field static) (field static static (init (num 0x4000000000000000))) (method static async get (params) (body)) (method async (params) (body)))",
      "static;",
      "static x;"
    ),
    js(
      "a class base looser than a call is grouped",
      "class A extends (a || b) {}",
      "(class A (extends (binary or (name a) (name b))))",
      "a || b",
      "a && b"
    ),
    js(
      "a getter is outside the grammar",
      "class A { get a() { return 1; } }",
      "(class A (unsupported class-member))",
      "get a()",
      "a()"
    ),
    ts(
      "a typed class",
      "class A { x: number; m(a: string): void {} }",
      "(class A (field x (ty number)) (method m (params (bind a (ty string))) (returns (ty void)) (body)))",
      "x: number",
      "x: string"
    ),
    ts(
      "a readonly field is outside the grammar",
      "class A { readonly x = 1; }",
      "(class A (unsupported class-member))",
      "readonly x",
      "x"
    ),
    ts(
      "an implementing class is outside the grammar",
      "class A implements B {}",
      "(unsupported class-form)",
      " implements B",
      ""
    ),
    module(
      "an exported class",
      "export class A extends B { x = 1; }",
      "(export class A (extends (name B)) (field x (init (num 0x3ff0000000000000))))",
      "export class A",
      "class A"
    ),
    module(
      "import for effect",
      "import 'x';",
      "(import \"x\")",
      "'x'",
      "'y'"
    ),
    module(
      "named import with a rename",
      "import { a, b as c } from 'x';",
      "(import \"x\" (names (a a) (b c)))",
      "b as c",
      "b as d"
    ),
    module(
      "an empty named import is not an import for effect",
      "import {} from 'x';",
      "(import \"x\" (names))",
      "import {} from 'x';",
      "import 'x';"
    ),
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "a type import is not a value import",
        "import type { A, B as C } from 'x';",
        "(import type \"x\" (names (A A) (B C)))",
        "import type {",
        "import {"
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "an empty type import",
        "import type {} from 'x';",
        "(import type \"x\" (names))",
        "type {}",
        "{}"
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "a type modifier on one name is outside the grammar",
        "import { type A, b } from 'x';",
        "(import \"x\" (names (unsupported type-specifier) (b b)))",
        "type A",
        "A"
      )
    },
    module(
      "a last export marker with no import or export beside it is read as nothing",
      "(function () {})();\nexport {};",
      "(iife)",
      "export {};",
      "export {};\nexport {};"
    ),
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "an exported interface with a required and an optional member",
        "export interface P { a: string; b?: number; }",
        "(export interface P (prop a (ty string)) (opt b (ty number)))",
        "b?:",
        "b:"
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "an exported type alias",
        "export type I = string;",
        "(export type I (ty string))",
        "string;",
        "number;"
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "an interface that extends another is outside the grammar",
        "export interface P extends Q {}",
        "(unsupported export-declaration)",
        " extends Q",
        ""
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "an interface with a type parameter is outside the grammar",
        "export interface P<T> {}",
        "(unsupported export-declaration)",
        "<T>",
        ""
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "a declared interface is outside the grammar",
        "export declare interface P {}",
        "(unsupported export-declaration)",
        "declare ",
        ""
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "a method signature in an interface is outside the grammar",
        "export interface P { a(): void; }",
        "(export interface P (unsupported type-member))",
        "a(): void",
        "a: () => void"
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "a type alias with a type parameter is outside the grammar",
        "export type I<T> = T;",
        "(unsupported export-declaration)",
        "<T> = T",
        " = string"
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "a declared type alias is outside the grammar",
        "export declare type I = string;",
        "(unsupported export-declaration)",
        "declare ",
        ""
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "a type-only export marker is outside the grammar",
        "export type {};",
        "(unsupported statement)",
        "type {}",
        "{}"
      )
    },
    module(
      "an export marker beside an import is outside the grammar",
      "import 'x';\nexport {};",
      "(import \"x\") (unsupported statement)",
      "'x'",
      "'y'"
    ),
    module(
      "export const",
      "export const a = 1;",
      &std::format!("(export const (bind a) {one})"),
      "export const",
      "export let"
    ),
    module(
      "export let with no initializer",
      "export let a;",
      "(export let (bind a))",
      "export let a;",
      "export let a = 1;"
    ),
    module(
      "an empty module is the one statement `export {};`",
      "export {};",
      "",
      "export {};",
      "export {};\nexport {};"
    ),
    module(
      "a run is the house IIFE",
      "(function () { return; })();",
      "(iife (return))",
      "return;",
      "return a;"
    ),
    js(
      "conditional",
      "x(a ? b : c);",
      "(expr (call (name x) (cond (name a) (name b) (name c))))",
      "a ? b : c",
      "a ? c : b"
    ),
    js(
      "a conditional whose test is a conditional keeps its group",
      "x((a ? b : c) ? d : e);",
      "(expr (call (name x) (cond (cond (name a) (name b) (name c)) (name d) (name e))))",
      "(a ? b : c) ? d : e",
      "a ? b : c ? d : e"
    ),
    js(
      "a conditional in the alternate chains to the right",
      "x(a ? b : c ? d : e);",
      "(expr (call (name x) (cond (name a) (name b) (cond (name c) (name d) (name e)))))",
      "a ? b : c ? d : e",
      "(a ? b : c) ? d : e"
    ),
    ts(
      "a conditional with an annotated arrow in the consequent",
      "x(a ? (): void => { return; } : b);",
      "(expr (call (name x) (cond (name a) (arrow (params) (returns (ty void)) (body (return))) (name b))))",
      "(): void",
      "(): null"
    ),
    js(
      "a construct with arguments",
      "x(new Foo(a, b));",
      "(expr (call (name x) (new (name Foo) (name a) (name b))))",
      "(a, b)",
      "(b, a)"
    ),
    js(
      "a construct with no arguments",
      "x(new Foo());",
      "(expr (call (name x) (new (name Foo))))",
      "new Foo()",
      "new Bar()"
    ),
    js(
      "a call as the callee keeps its group",
      "x(new (f())());",
      "(expr (call (name x) (new (call (name f)))))",
      "new (f())()",
      "new f()()"
    ),
    js(
      "a member of a call as the callee keeps its group",
      "x(new (f().x)());",
      "(expr (call (name x) (new (member (call (name f)) x))))",
      "new (f().x)()",
      "new f().x()"
    ),
    js(
      "a member path as the callee",
      "x(new a.b.C());",
      "(expr (call (name x) (new (member (member (name a) b) C))))",
      "a.b.C",
      "a.b.D"
    ),
    js(
      "a construct in the callee chain needs no group",
      "x(new new Foo().bar());",
      "(expr (call (name x) (new (member (new (name Foo)) bar))))",
      ".bar()",
      ".baz()"
    ),
    js(
      "a construct as the callee of a construct",
      "x(new new Foo()());",
      "(expr (call (name x) (new (new (name Foo)))))",
      "new new Foo()()",
      "new Foo()()"
    ),
    js(
      "a member of a construct",
      "x(new Foo().bar);",
      "(expr (call (name x) (member (new (name Foo)) bar)))",
      ".bar",
      ".baz"
    ),
    js(
      "a call of a construct",
      "x(new Foo()(a));",
      "(expr (call (name x) (call (new (name Foo)) (name a))))",
      "()(a)",
      "(a)()"
    ),
    js(
      "a loose callee keeps its group",
      "x(new (a || b)());",
      "(expr (call (name x) (new (binary or (name a) (name b)))))",
      "(a || b)",
      "(a && b)"
    ),
    ts(
      "a construct under TypeScript",
      "x(new Foo(a));",
      "(expr (call (name x) (new (name Foo) (name a))))",
      "Foo(a)",
      "Foo(b)"
    ),
    js(
      "an empty array",
      "x([]);",
      "(expr (call (name x) (array)))",
      "[]",
      "[a]"
    ),
    js(
      "a nested array",
      "x([a, [b]]);",
      "(expr (call (name x) (array (name a) (array (name b)))))",
      "[a, [b]]",
      "[[a], b]"
    ),
    js(
      "array items are assignment-level and never grouped",
      "x([a = b, () => {}, c ? d : e]);",
      "(expr (call (name x) (array (assign (name a) (name b)) (arrow (params) (body)) (cond (name c) (name d) (name e)))))",
      "c ? d : e",
      "c ? e : d"
    ),
    js(
      "greater than",
      "x(a > b);",
      "(expr (call (name x) (binary gt (name a) (name b))))",
      "a > b",
      "b > a"
    ),
    js(
      "a right-nested greater than keeps its group",
      "x(a > (b > c));",
      "(expr (call (name x) (binary gt (name a) (binary gt (name b) (name c)))))",
      "(b > c)",
      "b > c"
    ),
    js(
      "a sum binds tighter than greater than",
      "x(a + b > c);",
      "(expr (call (name x) (binary gt (binary add (name a) (name b)) (name c))))",
      "a + b > c",
      "a + (b > c)"
    ),
    js(
      "equality binds looser than greater than",
      "x((a === b) > c);",
      "(expr (call (name x) (binary gt (binary eq (name a) (name b)) (name c))))",
      "(a === b) > c",
      "a === b > c"
    ),
    js(
      "a one-line block comment",
      "/* note */\n  x();",
      "(comment block \"note\") (expr (call (name x)))",
      "note",
      "nope"
    ),
    js(
      "a one-line doc comment is not a block comment",
      "/** note */\n  x();",
      "(comment doc \"note\") (expr (call (name x)))",
      "/** ",
      "/* "
    ),
    ts(
      "a doc comment of several lines, one of them empty",
      "/**\n   * one\n   *\n   * two\n   */\n  x();",
      "(comment doc \"one\" \"\" \"two\") (expr (call (name x)))",
      "two",
      "too"
    ),
    js(
      "a comment's escapes are decoded",
      "/* a *\\/ b \\u{3c}/script \\\\ \\n */\n  x();",
      "(comment block \"a */ b </script \\\\ \\u{a}\") (expr (call (name x)))",
      "\\u{3c}",
      "\\u{3e}"
    ),
    js(
      "a comment is written where it sits",
      "x();\n  /* mid */\n  y();",
      "(expr (call (name x))) (comment block \"mid\") (expr (call (name y)))",
      "x();\n  /* mid */",
      "/* mid */\n  x();"
    ),
    js(
      "a comment after the last statement of a body",
      "x();\n  /* tail */",
      "(expr (call (name x))) (comment block \"tail\")",
      "/* tail */",
      "/* tail */\n  y();"
    ),
    js(
      "a comment inside a nested block stays inside it",
      "if (a) {\n    /* in */\n  }",
      "(if (name a) (then (comment block \"in\")))",
      "{\n    /* in */\n  }",
      "{\n  }\n  /* in */"
    ),
    js(
      "a line comment is outside the grammar",
      "// note\n  x();",
      "(unsupported comment) (expr (call (name x)))",
      "// note",
      "/* note */"
    ),
    js(
      "a comment in a shape the printer does not write is outside the grammar",
      "/*note*/\n  x();",
      "(unsupported comment) (expr (call (name x)))",
      "/*note*/",
      "/* note */"
    ),
    js(
      "less than",
      "x((a < b));",
      "(expr (call (name x) (binary lt (name a) (name b))))",
      "a < b",
      "b < a"
    ),
    ts(
      "less than or equal",
      "x(a <= b);",
      "(expr (call (name x) (binary le (name a) (name b))))",
      "<=",
      ">="
    ),
    js(
      "greater than or equal",
      "x(a >= b);",
      "(expr (call (name x) (binary ge (name a) (name b))))",
      ">=",
      ">"
    ),
    ts(
      "a grouped less than on the left of a greater than is a comparison in TypeScript",
      "x((a < b) > (c));",
      "(expr (call (name x) (binary gt (binary lt (name a) (name b)) (name c))))",
      "(a < b) > (c)",
      "a < b > (c)"
    ),
    ts(
      "an ungrouped less than before a grouped operand is a call with type arguments in TypeScript",
      "x(a < b > (c));",
      "(expr (call (name x) (unsupported call-type-arguments)))",
      "a < b > (c)",
      "(a < b) > (c)"
    ),
    js(
      "the same text is two comparisons in JavaScript",
      "x(a < b > (c));",
      "(expr (call (name x) (binary gt (binary lt (name a) (name b)) (name c))))",
      "a < b > (c)",
      "a < (b > (c))"
    ),
    ts(
      "two arguments, the first an ungrouped less than, are one call with type arguments in TypeScript",
      "x(a < b, c > (d));",
      "(expr (call (name x) (unsupported call-type-arguments)))",
      "a < b, c",
      "(a < b), c"
    ),
    ts(
      "a function declaration with a typed parameter and a return annotation",
      "function add(left: number, right): number {\n    return left;\n  }",
      "(function add (params (bind left (ty number)) (bind right)) (returns (ty number)) (body (return (name left))))",
      "left: number, right",
      "right, left: number"
    ),
    js(
      "a function declaration is not the arrow of the same body",
      "function f() {}",
      "(function f (params) (body))",
      "function f() {}",
      "const f = () => {};"
    ),
    js(
      "a declaration's name is part of its digest",
      "function one() {}\n  function two() {}",
      "(function one (params) (body)) (function two (params) (body))",
      "one",
      "uno"
    ),
    js(
      "an async function declaration (in the grammar since TW-11 L2; the owner's permission for this row, 2026-11-15)",
      "async function f() {}",
      "(async function f (params) (body))",
      "async function",
      "function"
    ),
    js(
      "a generator declaration is outside the grammar",
      "function* f() {}",
      "(unsupported function-form)",
      "function*",
      "function"
    ),
    js(
      "a rest parameter on a declaration is outside the grammar",
      "function f(...all) {}",
      "(unsupported function-form)",
      "...all",
      "all"
    ),
    js(
      "an async arrow is not the plain arrow",
      "x(async (a) => {
    return a;
  });",
      "(expr (call (name x) (asyncarrow (params (bind a)) (body (return (name a))))))",
      "async (a)",
      "(a)"
    ),
    js(
      "await is a prefix operator over its operand",
      "x(async () => {
    return await a.b;
  });",
      "(expr (call (name x) (asyncarrow (params) (body (return (await (member (name a) b)))))))",
      "await a.b",
      "(await a).b"
    ),
    js(
      "an async generator declaration is outside the grammar",
      "async function* f() {}",
      "(unsupported function-form)",
      "async function*",
      "async function"
    ),
    js(
      "a template with two holes",
      "x(`a${p}b${q}`);",
      "(expr (call (name x) (template \"a\" (name p) \"b\" (name q) \"\")))",
      "b${q}",
      "${q}b"
    ),
    ts(
      "a template's escapes are cooked",
      "x(`\\`\\${\\u003c\\n${p}`);",
      "(expr (call (name x) (template \"`${<\\u{a}\" (name p) \"\")))",
      "\\u003c",
      "\\u003e"
    ),
    js(
      "a hole holds a whole expression",
      "x(`${a + b}`);",
      "(expr (call (name x) (template \"\" (binary add (name a) (name b)) \"\")))",
      "a + b",
      "a - b"
    ),
    js(
      "a template is not the concatenation",
      "x(`a${p}`);",
      "(expr (call (name x) (template \"a\" (name p) \"\")))",
      "`a${p}`",
      "'a' + p"
    ),
    js(
      "a coalesce beside an or keeps its group",
      "x((a ?? b) || c);",
      "(expr (call (name x) (binary or (binary coalesce (name a) (name b)) (name c))))",
      "(a ?? b) || c",
      "a ?? (b || c)"
    ),
    js(
      "an optional link ends its own chain",
      "x(a?.b);",
      "(expr (call (name x) (chain (optmember (name a) b))))",
      "a?.b",
      "a.b"
    ),
    js(
      "a member after an optional link is in the same chain",
      "x(a?.b.c);",
      "(expr (call (name x) (chain (member (optmember (name a) b) c))))",
      "a?.b.c",
      "(a?.b).c"
    ),
    js(
      "a call on an optional link is in the same chain",
      "x(a?.b());",
      "(expr (call (name x) (chain (call (optmember (name a) b)))))",
      "a?.b()",
      "(a?.b)()"
    ),
    js(
      "an optional call is in the grammar since TW-11 (the owner's permission for this row, 2026-11-18)",
      "x(a?.());",
      "(expr (call (name x) (chain (optcall (name a)))))",
      "a?.()",
      "a()"
    ),
    js(
      "an optional call on a member keeps the member as its callee",
      "x(a.b?.(c));",
      "(expr (call (name x) (chain (optcall (member (name a) b) (name c)))))",
      "a.b?.(c)",
      "a?.b(c)"
    ),
    js(
      "a member after an optional call is in the same chain",
      "x(a?.().b);",
      "(expr (call (name x) (chain (member (optcall (name a)) b))))",
      "a?.().b",
      "(a?.()).b"
    ),
    js(
      "an optional index is a link of its chain",
      "x(a?.['b']);",
      "(expr (call (name x) (chain (optindex (name a) (str \"b\")))))",
      "a?.['b']",
      "a['b']"
    ),
    js(
      "a spread among the arguments of a call",
      "x(a, ...b, c);",
      "(expr (call (name x) (name a) (spread (name b)) (name c)))",
      "...b",
      "b"
    ),
    js(
      "a spread among the arguments of a new",
      "x(new F(...a));",
      "(expr (call (name x) (new (name F) (spread (name a)))))",
      "...a",
      "a"
    ),
    js(
      "a spread among the items of an array",
      "x([...a, b]);",
      "(expr (call (name x) (array (spread (name a)) (name b))))",
      "[...a, b]",
      "[a, b]"
    ),
    js(
      "a spread takes a whole conditional",
      "x(...a ? b : c);",
      "(expr (call (name x) (spread (cond (name a) (name b) (name c)))))",
      "...a ? b : c",
      "...a"
    ),
    js(
      "a throw",
      "throw a;",
      "(throw (name a))",
      "throw a",
      "return a"
    ),
    js(
      "a try with a catch and a finally",
      "try { a(); } catch (e) { b(); } finally { c(); }",
      "(try (block (expr (call (name a)))) (catch e (expr (call (name b)))) (finally (expr (call (name c)))))",
      "catch (e)",
      "catch"
    ),
    js(
      "a catch with no parameter",
      "try { a(); } catch { b(); }",
      "(try (block (expr (call (name a)))) (catch (expr (call (name b)))))",
      "catch {",
      "finally {"
    ),
    js(
      "a destructured catch parameter is outside the grammar",
      "try { a(); } catch ({ e }) { b(); }",
      "(try (block (expr (call (name a)))) (catch (unsupported catch-parameter) (expr (call (name b)))))",
      "({ e })",
      "(e)"
    ),
    js(
      "a for of",
      "for (const a of b) { c(); }",
      "(forof a (name b) (body (expr (call (name c)))))",
      "const a of b",
      "const b of a"
    ),
    js(
      "a for of that binds with let is outside the grammar",
      "for (let a of b) { c(); }",
      "(unsupported for-of-form)",
      "let a",
      "const a"
    ),
    js(
      "a while that breaks",
      "while (a) { break; }",
      "(while (name a) (body (break)))",
      "break",
      "continue"
    ),
    js(
      "a while that continues",
      "while (a) { continue; }",
      "(while (name a) (body (continue)))",
      "while (a)",
      "while (b)"
    ),
    js(
      "a computed member with a string key",
      "x(a['b-c']);",
      "(expr (call (name x) (index (name a) (str \"b-c\"))))",
      "['b-c']",
      "['b-d']"
    ),
    js(
      "a computed member with an integer key",
      "x(a[0]);",
      "(expr (call (name x) (index (name a) (num 0x0000000000000000))))",
      "a[0]",
      "a['0']"
    ),
    js(
      "a computed member with a run-time key",
      "x(a[i]);",
      "(expr (call (name x) (index (name a) (name i))))",
      "a[i]",
      "a[j]"
    ),
    js(
      "undefined, read as a name",
      "x(a === undefined);",
      "(expr (call (name x) (binary eq (name a) (name undefined))))",
      "undefined",
      "null"
    ),
    js(
      "an assignment to a computed member",
      "a['b-c'] = d;",
      "(expr (assign (index (name a) (str \"b-c\")) (name d)))",
      "a['b-c']",
      "a.b"
    ),
    js(
      "a computed member inside an optional chain",
      "x(a?.b['c-d']);",
      "(expr (call (name x) (chain (index (optmember (name a) b) (str \"c-d\")))))",
      "a?.b['c-d']",
      "(a?.b)['c-d']"
    ),
    js(
      "an optional index with a quoted key is a link of its chain",
      "x(a?.['b-c']);",
      "(expr (call (name x) (chain (optindex (name a) (str \"b-c\")))))",
      "a?.['b-c']",
      "a['b-c']"
    ),
    js(
      "a negation of a name",
      "x(-a);",
      "(expr (call (name x) (unary neg (name a))))",
      "-a",
      "!a"
    ),
    js(
      "a negation of a negative number is not a number",
      "x(- -1);",
      "(expr (call (name x) (unary neg (num 0xbff0000000000000))))",
      "- -1",
      "-1"
    ),
    js(
      "exponentiation is right-associative",
      "x(a ** b ** c);",
      "(expr (call (name x) (binary pow (name a) (binary pow (name b) (name c)))))",
      "a ** b ** c",
      "(a ** b) ** c"
    ),
    js(
      "a negation on the left of a power is grouped",
      "x((-a) ** b);",
      "(expr (call (name x) (binary pow (unary neg (name a)) (name b))))",
      "(-a) ** b",
      "-(a ** b)"
    ),
    js(
      "a property presence test",
      "x('k' in o);",
      "(expr (call (name x) (binary in (str \"k\") (name o))))",
      "'k' in o",
      "'k' instanceof o"
    ),
    js(
      "a switch with a case that breaks, an empty case and a default",
      "switch (a) { case 1: { b(); break; } case 2: {} default: { c(); } }",
      "(switch (name a) (case (num 0x3ff0000000000000) (body (expr (call (name b))) (break))) (case (num 0x4000000000000000) (body)) (default (body (expr (call (name c))))))",
      "case 2",
      "case 3"
    ),
    js(
      "a default before a case keeps its place",
      "switch (a) { default: {} case 1: {} }",
      "(switch (name a) (default (body)) (case (num 0x3ff0000000000000) (body)))",
      "default: {} case 1: {}",
      "case 1: {} default: {}"
    ),
    js(
      "a case body that is not one block is outside the grammar",
      "switch (a) { case 1: b(); }",
      "(switch (name a) (case (num 0x3ff0000000000000) (body (unsupported case-form))))",
      "b();",
      "{ b(); }"
    ),
    js(
      "an empty switch",
      "switch (a) {}",
      "(switch (name a))",
      "(a)",
      "(b)"
    ),
    module(
      "a default import",
      "import a from 'x';",
      "(import \"x\" (default a))",
      "import a from",
      "import { a } from"
    ),
    module(
      "a namespace import",
      "import * as a from 'x';",
      "(import \"x\" (namespace a))",
      "* as a",
      "a"
    ),
    module(
      "a default import beside named ones is outside the grammar",
      "import a, { b } from 'x';",
      "(import \"x\" (names (unsupported default-import) (b b)))",
      "a, { b }",
      "{ b }"
    ),
    module(
      "a default export of an expression",
      "export default { a: 1 };",
      "(export default (object (entry \"a\" (num 0x3ff0000000000000))))",
      "export default { a: 1 };",
      "export const d = { a: 1 };"
    ),
    module(
      "a default export of a function declaration is outside the grammar",
      "export default function f() {}",
      "(unsupported export-default-declaration)",
      "export default function f() {}",
      "export function f() {}"
    ),
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      kind: typewright_oracle::source_kind::SourceKind::Classic,
      ..module(
        "an ambient var in a classic script",
        "declare var a: string | undefined;",
        "(declare var (bind a (ty union (ty string) (ty undefined))))",
        "var a",
        "let a"
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "an ambient var in a module's global block",
        "declare global {\n  var a: string;\n}\nexport {};",
        "(declare global (var (bind a (ty string))))",
        "var a",
        "let a"
      )
    },
    Row {
      language: typewright_oracle::language::Language::TypeScript,
      ..module(
        "an ambient var with no type is marked",
        "declare var a;",
        "(unsupported ambient-declaration)",
        "a;",
        "a: string;"
      )
    },
    ts(
      "a readonly array",
      "let u: readonly string[];",
      "(let (bind u (ty readonlyarray (ty string))))",
      "readonly string[]",
      "string[]"
    ),
    ts(
      "a readonly array of a union keeps its group",
      "let u: readonly (string | null)[];",
      "(let (bind u (ty readonlyarray (ty union (ty string) (ty null)))))",
      "null",
      "number"
    ),
    ts(
      "an array of readonly arrays keeps its group",
      "let u: (readonly string[])[];",
      "(let (bind u (ty array (ty readonlyarray (ty string)))))",
      "(readonly string[])[]",
      "readonly string[][]"
    ),
    ts(
      "readonly before another type is outside the grammar",
      "let u: readonly [string];",
      "(let (bind u (unsupported readonly-type)))",
      "[string]",
      "string[]"
    ),
    ts(
      "ReadonlyArray is outside the grammar",
      "let u: ReadonlyArray<string>;",
      "(let (bind u (unsupported type-reference)))",
      "ReadonlyArray<string>",
      "readonly string[]"
    ),
    ts(
      "a qualified type name keeps its namespace and every member",
      "let u: chrome.runtime.Port;",
      "(let (bind u (ty qualified chrome runtime Port)))",
      "chrome.runtime.Port",
      "chrome.Port"
    ),
    ts(
      "a two-part qualified type name",
      "let u: a.B;",
      "(let (bind u (ty qualified a B)))",
      "a.B",
      "B"
    ),
    ts(
      "a qualified type name keeps its members in order",
      "let u: a.b.C;",
      "(let (bind u (ty qualified a b C)))",
      "a.b.C",
      "b.a.C"
    ),
    ts(
      "a qualified type name with type arguments is outside the grammar",
      "let u: a.B<string>;",
      "(let (bind u (unsupported type-reference)))",
      "a.B<string>",
      "a.B"
    ),
    ts(
      "an import type keeps its specifier",
      "type Page = import('./bindings/Page').Page;",
      "(type Page (ty import \"./bindings/Page\" Page))",
      "('./bindings/Page')",
      "('./bindings/Item')"
    ),
    ts(
      "an import type keeps the name it reads",
      "let u: import('./bindings/Page').Page;",
      "(let (bind u (ty import \"./bindings/Page\" Page)))",
      ").Page;",
      ").Item;"
    ),
    ts(
      "an import type is not a qualified name",
      "let u: import('./bindings/Page').Page;",
      "(let (bind u (ty import \"./bindings/Page\" Page)))",
      "import('./bindings/Page').Page",
      "bindings.Page"
    ),
    ts(
      "an import type with type arguments is outside the grammar",
      "let u: import('./x').B<string>;",
      "(let (bind u (unsupported import-type)))",
      "<string>",
      ""
    ),
    ts(
      "an import type with import options is outside the grammar",
      "let u: import('./x', { with: { 'resolution-mode': 'import' } }).B;",
      "(let (bind u (unsupported import-type)))",
      ", { with: { 'resolution-mode': 'import' } }",
      ""
    ),
    ts(
      "an import type of a qualified name is outside the grammar",
      "let u: import('./x').a.B;",
      "(let (bind u (unsupported import-type)))",
      ".a.B",
      ".B"
    ),
    ts(
      "an import type of the module itself is outside the grammar",
      "let u: import('./x');",
      "(let (bind u (unsupported import-type)))",
      "import('./x')",
      "import('./x').B"
    ),
    ts(
      "a type query of globalThis keeps typeof",
      "let u: typeof globalThis;",
      "(let (bind u (ty typeof globalThis)))",
      "typeof globalThis",
      "globalThis"
    ),
    ts(
      "a type query of a class keeps its name",
      "let u: typeof AbortSignal | null;",
      "(let (bind u (ty union (ty typeof AbortSignal) (ty null))))",
      "typeof AbortSignal",
      "typeof AbortController"
    ),
    ts(
      "an array of a type query is an array of the class",
      "let u: typeof AbortSignal[];",
      "(let (bind u (ty array (ty typeof AbortSignal))))",
      "typeof AbortSignal[]",
      "typeof AbortSignal"
    ),
    ts(
      "a qualified type query is outside the grammar",
      "let u: typeof a.B;",
      "(let (bind u (unsupported type-query)))",
      "typeof a.B",
      "typeof B"
    ),
    ts(
      "a type query with type arguments is outside the grammar",
      "let u: typeof f<number>;",
      "(let (bind u (unsupported type-query)))",
      "typeof f<number>",
      "typeof f"
    ),
  ]
}

#[test]
fn the_digest_of_each_node_kind_follows_the_grammar() {
  // Test: for every row, (1) the oracle's digest of the program equals the hand-written one; (2) the
  // tamper changes exactly one place in the text, the tampered text still parses, and its digest differs.
  // Justification: (1) holds the oracle's walker to the grammar, which is written in the generator's own
  // crate and is the other half of the comparison; (2) shows the check can FAIL on each kind of change, so
  // a printer that dropped a parenthesis, swapped two arguments or turned `else {` into `else if` could not
  // pass unnoticed. A tamper that did not parse would prove nothing (an error is not a digest).
  let mut failures = std::vec::Vec::new();
  for row in rows() {
    let found = typewright_oracle::digest::digest(&row.text, row.language, row.kind);
    match found {
      std::result::Result::Ok(digest) if digest == row.expected => {}
      std::result::Result::Ok(digest) => failures.push(std::format!(
        "[{}] the digest is not the grammar's:\n  expected {}\n  found    {digest}",
        row.label,
        row.expected
      )),
      std::result::Result::Err(error) => {
        failures.push(std::format!(
          "[{}] the program does not parse: {error}",
          row.label
        ));
        continue;
      }
    }
    if row.text.matches(row.from).count() != 1 {
      failures.push(std::format!(
        "[{}] the tamper `{}` must occur exactly once, it occurs {} times",
        row.label,
        row.from,
        row.text.matches(row.from).count()
      ));
      continue;
    }
    let tampered = row.text.replace(row.from, row.to);
    match typewright_oracle::digest::digest(&tampered, row.language, row.kind) {
      std::result::Result::Ok(digest) if digest != row.expected => {}
      std::result::Result::Ok(_) => failures.push(std::format!(
        "[{}] the tamper `{}` -> `{}` did not change the digest: the check cannot see it",
        row.label,
        row.from,
        row.to
      )),
      std::result::Result::Err(error) => failures.push(std::format!(
        "[{}] the tamper `{}` -> `{}` does not parse (so it proves nothing): {error}",
        row.label,
        row.from,
        row.to
      )),
    }
  }
  std::assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn a_construct_outside_the_grammar_is_marked_never_skipped() {
  // Test: each construct the grammar does not cover digests with ITS OWN `(unsupported ...)` marker (or
  // `(directive ...)`), and the marker is the one for that construct.
  // Justification: a construct the grammar does not cover must make the digests DIFFER, not vanish from the
  // comparison; a walker that silently skipped it would let a printer emit anything it liked there. The
  // marker is asserted exactly, so a walker that filed one construct under another's marker is seen too.
  let classic = typewright_oracle::source_kind::SourceKind::Classic;
  let language = typewright_oracle::language::Language::JavaScript;
  let wrapped = |statement: &str| std::format!("(function () {{\n  {statement}\n}})();\n");
  for (label, text, marker) in [
    ("for", wrapped("for (;;) {}"), "(unsupported statement)"),
    (
      "var",
      wrapped("var a = 1;"),
      "(unsupported declaration-kind)",
    ),
    ("template", wrapped("x(`t`);"), "(unsupported expression)"),
    (
      "a spread argument is in the grammar since TW-11 (the owner's permission for this row, 2026-11-18)",
      wrapped("x(...a);"),
      "(spread (name a))",
    ),
    (
      "an object spread is in the grammar since L8 (the owner's permission for this row, 2026-11-28)",
      wrapped("x({ ...a });"),
      "(spread (name a))",
    ),
    (
      "compound assignment",
      wrapped("a += 1;"),
      "(unsupported compound-assignment)",
    ),
    (
      "a directive",
      std::string::String::from("'use strict';\n(function () {})();\n"),
      "(directive \"use strict\")",
    ),
    (
      "else if",
      wrapped("if (a) {} else if (b) {}"),
      "(unsupported non-block-branch)",
    ),
    (
      "an IIFE with an argument",
      std::string::String::from("(function () {})(1);\n"),
      "(unsupported expression)",
    ),
    (
      "an IIFE with a parameter",
      std::string::String::from("(function (p) {})();\n"),
      "(unsupported expression)",
    ),
    (
      "an arrow with an expression body is in the grammar since I1 (the owner's permission for this row, 2026-11-28)",
      wrapped("x(() => 1);"),
      "(valuearrow (params) (num 0x3ff0000000000000))",
    ),
    (
      "an async arrow is in the grammar since TW-11 L2 (the owner's permission for this row, 2026-11-15)",
      wrapped("x(async () => {});"),
      "(asyncarrow (params) (body))",
    ),
    (
      "a default parameter",
      wrapped("x((p = 1) => {});"),
      "(unsupported parameter-form)",
    ),
    (
      "destructuring is in the grammar since TW-11 (the owner's permission for this row, 2026-11-18)",
      wrapped("const { a } = b;"),
      "(const (destructure (object (prop a (bind a)))) (name b))",
    ),
    (
      "a destructured parameter",
      wrapped("x(({ a }) => {});"),
      "(unsupported destructuring)",
    ),
    (
      "a computed key in a pattern",
      wrapped("const { [k]: v } = b;"),
      "(unsupported pattern-key)",
    ),
    (
      "a rest that is a pattern",
      wrapped("const [...[a]] = b;"),
      "(unsupported pattern-rest)",
    ),
    (
      "two declarators",
      wrapped("const a = 1, b = 2;"),
      "(unsupported multiple-declarators)",
    ),
    (
      "an optional computed member is in the grammar since 0.2.0's optional index (the owner's permission for this row, 2026-11-18, \"Yes, each as it lands\")",
      wrapped("a?.[b]();"),
      "(chain (call (optindex (name a) (name b))))",
    ),
    (
      "a method definition",
      wrapped("x({ m() {} });"),
      "(unsupported property-form)",
    ),
    (
      "a shorthand property",
      wrapped("x({ a });"),
      "(unsupported property-form)",
    ),
    (
      "a coalesce is in the grammar since TW-11 L5 (the owner's permission for this row, 2026-11-17)",
      wrapped("x(a ?? b);"),
      "(binary coalesce (name a) (name b))",
    ),
    (
      "an async arrow with an expression body is in the grammar since TW-11 typed async (the owner's permission for this row, 2026-11-28)",
      wrapped("x(async () => 1);"),
      "(asyncvaluearrow (params) (num 0x3ff0000000000000))",
    ),
  ] {
    let digest = typewright_oracle::digest::digest(&text, language, classic);
    let digest = digest.unwrap_or_else(|error| std::panic!("[{label}] {error}"));
    std::assert!(
      digest.contains(marker),
      "[{label}] expected the marker {marker}, got: {digest}"
    );
  }
}

#[test]
fn a_corpus_pair_whose_model_digest_is_wrong_names_the_pair()
-> std::result::Result<(), std::string::String> {
  // Test: a corpus whose `.ts` and `.js` are fine (they parse and erase consistently) but whose digest says
  // the model was a different program is refused as `InPair`, naming the pair, wrapping a `DigestMismatch`.
  // Justification: this is the whole point of the check at the level the gate runs it: text that is a valid,
  // self-consistent pair but is not the program that was built. The pair-level checks alone pass it.
  let directory = scratch("digest-wrong-corpus").map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.ts"), PROGRAM).map_err(|e| e.to_string())?;
  std::fs::write(directory.join("a.classic.js"), PROGRAM).map_err(|e| e.to_string())?;
  std::fs::write(
    directory.join("a.classic.digest"),
    DIGEST.replace("(const (bind a)", "(const (bind b)"),
  )
  .map_err(|e| e.to_string())?;
  match refusal(&directory)? {
    typewright_oracle::oracle_error::OracleError::InPair { pair, source } => {
      std::assert_eq!(pair, "a.classic");
      std::assert!(
        std::matches!(
          *source,
          typewright_oracle::oracle_error::OracleError::DigestMismatch { .. }
        ),
        "{source:?}"
      );
    }
    other => std::panic!("expected InPair, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn the_new_nodes_mark_what_their_grammar_does_not_cover_never_skipping_it() {
  // Test: a spread argument to `new`, a spread array element, an array hole and a `new` with type arguments
  // (read as TypeScript) each digest with their own `(unsupported ...)` marker.
  // Justification: the grammar covers a `new` with plain arguments and an array of plain items; anything else in
  // those two nodes must make the digests DIFFER, not vanish from the comparison, and the marker is asserted
  // exactly so a walker that filed one construct under another's marker is seen too.
  let classic = typewright_oracle::source_kind::SourceKind::Classic;
  let javascript = typewright_oracle::language::Language::JavaScript;
  let typescript = typewright_oracle::language::Language::TypeScript;
  let wrapped = |statement: &str| std::format!("(function () {{\n  {statement}\n}})();\n");
  for (label, language, text, marker) in [
    (
      "a spread argument to new is in the grammar since TW-11 (the owner's permission for this row, 2026-11-18)",
      javascript,
      wrapped("x(new Foo(...a));"),
      "(spread (name a))",
    ),
    (
      "a spread array element is in the grammar since TW-11 (the owner's permission for this row, 2026-11-18)",
      javascript,
      wrapped("x([...a]);"),
      "(spread (name a))",
    ),
    (
      "an array hole",
      javascript,
      wrapped("x([,]);"),
      "(unsupported array-hole)",
    ),
    (
      "a new with type arguments",
      typescript,
      wrapped("x(new Foo<T>());"),
      "(unsupported type-arguments)",
    ),
  ] {
    let digest = typewright_oracle::digest::digest(&text, language, classic);
    let digest = digest.unwrap_or_else(|error| std::panic!("[{label}] {error}"));
    std::assert!(
      digest.contains(marker),
      "[{label}] expected the marker {marker}, got: {digest}"
    );
  }
}

const PUBLISHING: &str = "(function () {\n  publish('a', 1);\n})();\n";
const PUBLISHING_DIGEST: &str = "ts (program (iife (expr (call (name publish) (str \"a\") (num 0x3ff0000000000000)))))\njs (program (iife (expr (call (name publish) (str \"a\") (num 0x3ff0000000000000)))))\n";

/// A scratch corpus holding the one pair `a.classic` with `program` and `digest`, and a `.shipped` marker
/// holding `marker` when one is given.
fn shipped_corpus(
  name: &str,
  program: &str,
  digest: &str,
  marker: std::option::Option<&str>,
) -> std::result::Result<std::path::PathBuf, std::string::String> {
  let directory = scratch(name).map_err(|e| e.to_string())?;
  for (file, text) in [
    ("a.classic.ts", program),
    ("a.classic.js", program),
    ("a.classic.digest", digest),
  ] {
    std::fs::write(directory.join(file), text).map_err(|e| e.to_string())?;
  }
  if let std::option::Option::Some(marker) = marker {
    std::fs::write(directory.join("a.classic.shipped"), marker).map_err(|e| e.to_string())?;
  }
  std::result::Result::Ok(directory)
}

#[test]
fn a_shipped_pair_that_names_a_test_host_capability_is_refused()
-> std::result::Result<(), std::string::String> {
  // Test: a pair that calls `publish` and is marked shipped with that name is refused, naming the pair, the
  // name, the first projection checked and the byte; the SAME pair with no marker passes, and a shipped pair
  // that does not name it passes.
  // Justification: `publish` exists only in the test host. This is the check that a program meant to ship
  // does not use it; the two controls show the refusal comes from the marker and the name, not from the pair.
  let refused = refusal(&shipped_corpus(
    "shipped-publishing",
    PUBLISHING,
    PUBLISHING_DIGEST,
    std::option::Option::Some("publish\n"),
  )?)?;
  match refused {
    typewright_oracle::oracle_error::OracleError::InPair { pair, source } => {
      std::assert_eq!(pair, "a.classic");
      match *source {
        typewright_oracle::oracle_error::OracleError::ReservedName {
          name,
          language,
          offset,
        } => {
          std::assert_eq!(name, "publish");
          std::assert_eq!(language, typewright_oracle::language::Language::TypeScript);
          std::assert_eq!(offset, 17);
        }
        other => std::panic!("expected ReservedName, got {other:?}"),
      }
    }
    other => std::panic!("expected InPair, got {other:?}"),
  }
  for (name, program, digest, marker) in [
    (
      "unmarked-publishing",
      PUBLISHING,
      PUBLISHING_DIGEST,
      std::option::Option::None,
    ),
    (
      "shipped-clean",
      PROGRAM,
      DIGEST,
      std::option::Option::Some("publish\n"),
    ),
    (
      "shipped-other-name",
      PUBLISHING,
      PUBLISHING_DIGEST,
      std::option::Option::Some("announce\n"),
    ),
  ] {
    let verdict =
      typewright_oracle::corpus::check_corpus(&shipped_corpus(name, program, digest, marker)?);
    std::assert!(
      std::matches!(verdict, std::result::Result::Ok(1)),
      "{name}: {verdict:?}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn a_marker_that_checks_nothing_or_marks_no_pair_is_refused()
-> std::result::Result<(), std::string::String> {
  // Test: an empty `.shipped` marker, one holding only blank lines, and a marker with no `.ts` beside it are
  // each a `Corpus` refusal naming the marker.
  // Justification: a marker that reserves nothing would make every program pass the scan; a marker for a pair
  // that is not there means the generator and the corpus disagree about what exists.
  for (name, marker) in [("shipped-empty", ""), ("shipped-blank", "\n\n")] {
    match refusal(&shipped_corpus(
      name,
      PROGRAM,
      DIGEST,
      std::option::Option::Some(marker),
    )?)? {
      typewright_oracle::oracle_error::OracleError::Corpus { file, reason } => {
        std::assert!(file.ends_with("a.classic.shipped"), "{file}");
        std::assert!(reason.contains("lists no reserved name"), "{reason}");
      }
      other => std::panic!("{name}: expected Corpus, got {other:?}"),
    }
  }
  let directory = shipped_corpus("shipped-orphan", PROGRAM, DIGEST, std::option::Option::None)?;
  std::fs::write(directory.join("gone.classic.shipped"), "publish\n").map_err(|e| e.to_string())?;
  match refusal(&directory)? {
    typewright_oracle::oracle_error::OracleError::Corpus { file, reason } => {
      std::assert!(file.ends_with("gone.classic.shipped"), "{file}");
      std::assert!(reason.contains("no .ts"), "{reason}");
    }
    other => std::panic!("expected Corpus, got {other:?}"),
  }
  std::result::Result::Ok(())
}

/// A scratch corpus holding the one pair `a.classic` of `PROGRAM`, with a `.environment` marker holding `label`.
fn labelled_corpus(
  name: &str,
  label: &str,
) -> std::result::Result<std::path::PathBuf, std::string::String> {
  let directory = shipped_corpus(name, PROGRAM, DIGEST, std::option::Option::None)?;
  std::fs::write(directory.join("a.classic.environment"), label).map_err(|e| e.to_string())?;
  std::result::Result::Ok(directory)
}

#[test]
fn a_pair_labelled_with_its_environment_passes() -> std::result::Result<(), std::string::String> {
  // Test: a pair with a `.environment` marker naming `service-worker` on one line passes, with or without the
  // line break, and counts as one pair.
  // Justification: the label is data for a type checker; the oracle reads it only to refuse a malformed one, so a
  // well-formed label must never turn a passing pair red.
  for (name, label) in [
    ("labelled", "service-worker\n"),
    ("labelled-no-break", "service-worker"),
  ] {
    let verdict = typewright_oracle::corpus::check_corpus(&labelled_corpus(name, label)?);
    std::assert!(
      std::matches!(verdict, std::result::Result::Ok(1)),
      "{name}: {verdict:?}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn a_label_that_names_no_environment_two_or_no_pair_is_refused()
-> std::result::Result<(), std::string::String> {
  // Test: an empty `.environment` marker, one holding a blank line, and one holding two lines are each a `Corpus`
  // refusal naming the marker; so is a marker with no `.ts` beside it.
  // Justification: a type checker chooses a library from the label, so a label that names nothing, or two
  // things, or a pair that is not there, would choose for a program nobody can say runs there.
  for (name, label) in [
    ("label-empty", ""),
    ("label-blank", " \n"),
    ("label-two", "page\nworker\n"),
  ] {
    match refusal(&labelled_corpus(name, label)?)? {
      typewright_oracle::oracle_error::OracleError::Corpus { file, reason } => {
        std::assert!(file.ends_with("a.classic.environment"), "{name}: {file}");
        std::assert!(
          reason.contains("one environment, on one line"),
          "{name}: {reason}"
        );
      }
      other => std::panic!("{name}: expected Corpus, got {other:?}"),
    }
  }
  let directory = labelled_corpus("label-orphan", "page\n")?;
  std::fs::write(directory.join("gone.classic.environment"), "page\n")
    .map_err(|e| e.to_string())?;
  match refusal(&directory)? {
    typewright_oracle::oracle_error::OracleError::Corpus { file, reason } => {
      std::assert!(file.ends_with("gone.classic.environment"), "{file}");
      std::assert!(reason.contains("no .ts"), "{reason}");
    }
    other => std::panic!("expected Corpus, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn l8_properties_and_static_blocks_have_distinct_digests() {
  // Test: digest the data, spread, computed accessor, computed method, nested rest, patterned rest and class cases.
  // Justification: the expression inside brackets is evaluated, and unsupported members must remain visible.
  for (body, expected) in [
    (
      "const o = { ...a, [k]: v, ['k']: w };",
      "(const (bind o) (object (spread (name a)) (computed (name k) (name v)) (computed (str \"k\") (name w))))",
    ),
    (
      "const o = { get [k]() {}, [k]() {} };",
      "(const (bind o) (object (unsupported property-form) (unsupported property-form)))",
    ),
    (
      "const { a: { ...r } } = x;",
      "(const (destructure (object (prop a (object (rest r))))) (name x))",
    ),
    (
      "const [...[a]] = x;",
      "(const (destructure (array (unsupported pattern-rest))) (name x))",
    ),
    (
      "class C { static { f(); } static {} get x() {} }",
      "(class C (static-block (expr (call (name f)))) (static-block) (unsupported class-member))",
    ),
  ] {
    let digest = typewright_oracle::digest::digest(
      &std::format!("(function () {{ {body} }})();"),
      typewright_oracle::language::Language::JavaScript,
      typewright_oracle::source_kind::SourceKind::Classic,
    )
    .unwrap();
    std::assert_eq!(digest, std::format!("(program (iife {expected}))"));
  }
}

#[test]
fn async_value_and_unsupported_signatures_have_distinct_digests() {
  // Test: a parameter and await survive the async arrow, while generic and rest parameters stay marked.
  // Justification: recognising async must preserve the marker for signatures outside the model.
  let ts = typewright_oracle::language::Language::TypeScript;
  for (source, expected) in [
    (
      "async (p) => await p",
      "(asyncvaluearrow (params (bind p)) (await (name p)))",
    ),
    ("async (...p) => p", "(unsupported expression-bodied-arrow)"),
    (
      "async <T>(p: T) => p",
      "(unsupported expression-bodied-arrow)",
    ),
  ] {
    std::assert_eq!(
      typewright_oracle::digest::expression_digest(source, ts).unwrap(),
      expected
    );
  }
}

/// A one-pair corpus whose pair carries a `.layer` marker holding `label`.
fn layered_corpus(
  name: &str,
  label: &str,
) -> std::result::Result<std::path::PathBuf, std::string::String> {
  let directory = shipped_corpus(name, PROGRAM, DIGEST, std::option::Option::None)?;
  std::fs::write(directory.join("a.classic.layer"), label).map_err(|e| e.to_string())?;
  std::result::Result::Ok(directory)
}

#[test]
fn a_pair_labelled_with_its_layer_passes() -> std::result::Result<(), std::string::String> {
  // Test: a pair with a `.layer` marker naming `typed` on one line passes, with or without the line break, and so
  // does a pair that also carries a `.environment` marker; each counts as one pair.
  // Justification: the label is data for a type verdict, which selects the stems it applies to by it; the oracle reads
  // it only to refuse a malformed one, so a well-formed label, alone or beside the environment label, must never turn
  // a passing pair red.
  for (name, label) in [("layered", "typed\n"), ("layered-no-break", "typed")] {
    let verdict = typewright_oracle::corpus::check_corpus(&layered_corpus(name, label)?);
    std::assert!(
      std::matches!(verdict, std::result::Result::Ok(1)),
      "{name}: {verdict:?}"
    );
  }
  let both = layered_corpus("layered-and-environment", "typed\n")?;
  std::fs::write(both.join("a.classic.environment"), "worker\n").map_err(|e| e.to_string())?;
  let verdict = typewright_oracle::corpus::check_corpus(&both);
  std::assert!(
    std::matches!(verdict, std::result::Result::Ok(1)),
    "{verdict:?}"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_layer_label_that_names_no_layer_two_or_no_pair_is_refused()
-> std::result::Result<(), std::string::String> {
  // Test: an empty `.layer` marker, one holding a blank line, and one holding two lines are each a `Corpus` refusal
  // naming the marker; so is a marker with no `.ts` beside it.
  // Justification: a type verdict selects the stems it applies to by the label, so a label that names nothing, or
  // two layers, or a pair that is not there, would select a program nobody can say was built through that layer.
  for (name, label) in [
    ("layer-empty", ""),
    ("layer-blank", " \n"),
    ("layer-two", "typed\nmodel\n"),
  ] {
    match refusal(&layered_corpus(name, label)?)? {
      typewright_oracle::oracle_error::OracleError::Corpus { file, reason } => {
        std::assert!(file.ends_with("a.classic.layer"), "{name}: {file}");
        std::assert!(
          reason.contains("one layer, on one line"),
          "{name}: {reason}"
        );
      }
      other => std::panic!("{name}: expected Corpus, got {other:?}"),
    }
  }
  let directory = layered_corpus("layer-orphan", "typed\n")?;
  std::fs::write(directory.join("gone.classic.layer"), "typed\n").map_err(|e| e.to_string())?;
  match refusal(&directory)? {
    typewright_oracle::oracle_error::OracleError::Corpus { file, reason } => {
      std::assert!(file.ends_with("gone.classic.layer"), "{file}");
      std::assert!(reason.contains("no .ts"), "{reason}");
    }
    other => std::panic!("expected Corpus, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_dynamic_import_digests_its_specifier_and_one_with_options_stays_marked() {
  // Test: `import('./a.js')` digests as `(dynimport …)` over its specifier, and `import('./a.js', {})`, with import
  // options, is `(unsupported expression)`.
  // Justification: the model prints only a one-argument dynamic import, so the oracle must read that one and mark the
  // rest, never skip the options.
  let js = typewright_oracle::language::Language::JavaScript;
  for (source, expected) in [
    ("import('./a.js')", "(dynimport (str \"./a.js\"))"),
    ("import('./a.js', {})", "(unsupported expression)"),
  ] {
    match typewright_oracle::digest::expression_digest(source, js) {
      std::result::Result::Ok(digest) => std::assert_eq!(digest, expected, "{source}"),
      std::result::Result::Err(error) => std::panic!("{source}: {error:?}"),
    }
  }
}

#[test]
fn a_regex_literal_digests_its_pattern_and_its_flags() {
  // Test: `/[^a-zA-Z0-9]/g` digests as `(regex "[^a-zA-Z0-9]" "g")`, and `/[a-z]/gi` keeps both flags.
  // Justification: the model prints only closed-class literals with the global flag, and the oracle must read the
  // pattern and every flag, so a printed literal that differed in either would not match the model's digest.
  let js = typewright_oracle::language::Language::JavaScript;
  for (source, expected) in [
    ("/[^a-zA-Z0-9]/g", "(regex \"[^a-zA-Z0-9]\" \"g\")"),
    ("/[a-z]/gi", "(regex \"[a-z]\" \"gi\")"),
  ] {
    match typewright_oracle::digest::expression_digest(source, js) {
      std::result::Result::Ok(digest) => std::assert_eq!(digest, expected, "{source}"),
      std::result::Result::Err(error) => std::panic!("{source}: {error:?}"),
    }
  }
}

#[test]
fn a_dynamic_import_of_a_computed_specifier_digests_the_specifier_expression() {
  // Test: `import(base + 'a.js')` digests as `(dynimport (binary add …))`, `import(flag ? 'a.js' : 'b.js')` as
  // `(dynimport (cond …))`, and a specifier string holding a quote, a double quote and an encoded `</script>` digests
  // the decoded text.
  // Justification: the model prints a specifier computed at run time inside the same import call as a sealed one,
  // so the oracle must read whatever expression the call holds, never only a string literal; the decoded string is
  // what the model holds, so an encoding the parser read differently would not match the model's digest.
  let js = typewright_oracle::language::Language::JavaScript;
  for (source, expected) in [
    (
      "import(base + 'a.js')",
      "(dynimport (binary add (name base) (str \"a.js\")))",
    ),
    (
      "import(flag ? 'a.js' : 'b.js')",
      "(dynimport (cond (name flag) (str \"a.js\") (str \"b.js\")))",
    ),
    (
      "import(base + 'it\\'s \"q\" \\u003c/script>')",
      "(dynimport (binary add (name base) (str \"it's \\\"q\\\" </script>\")))",
    ),
  ] {
    match typewright_oracle::digest::expression_digest(source, js) {
      std::result::Result::Ok(digest) => std::assert_eq!(digest, expected, "{source}"),
      std::result::Result::Err(error) => std::panic!("{source}: {error:?}"),
    }
  }
}

#[test]
fn a_whitespace_regex_literal_digests_its_escaped_pattern_and_its_flags_even_none() {
  // Test: `/\s+/g` digests as `(regex "\\s+" "g")` and `/\s+/`, with no flag, as `(regex "\\s+" "")`, the
  // backslash of the pattern escaped as the digest escapes every backslash; in TypeScript too; and the white-space
  // calls `text.replace(/\s+/g, ' ')` and `text.trim().split(/\s+/)` digest the literal as the call's argument.
  // Justification: the model prints these two literals for the white-space operations, the second with empty flags,
  // so the oracle must read the pattern's backslash and an absent flag exactly as the model's digest writes them, or
  // a printed literal that lost its backslash or gained a flag would still match.
  for language in [
    typewright_oracle::language::Language::JavaScript,
    typewright_oracle::language::Language::TypeScript,
  ] {
    for (source, expected) in [
      ("/\\s+/g", "(regex \"\\\\s+\" \"g\")"),
      ("/\\s+/", "(regex \"\\\\s+\" \"\")"),
      (
        "text.replace(/\\s+/g, ' ')",
        "(call (member (name text) replace) (regex \"\\\\s+\" \"g\") (str \" \"))",
      ),
      (
        "text.trim().split(/\\s+/)",
        "(call (member (call (member (name text) trim)) split) (regex \"\\\\s+\" \"\"))",
      ),
    ] {
      match typewright_oracle::digest::expression_digest(source, language) {
        std::result::Result::Ok(digest) => std::assert_eq!(digest, expected, "{source}"),
        std::result::Result::Err(error) => std::panic!("{source}: {error:?}"),
      }
    }
  }
}

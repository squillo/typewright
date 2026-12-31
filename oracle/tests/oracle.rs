//! The oracle's own proof: every check can FAIL, and the corpus gate runs on the generator's real output.
//!
//! A gate that cannot fail is not a gate (typewright-v1 TW-5), so each check has a control: a one-byte
//! tamper of a good pair that the check must refuse, with the refusal's KIND asserted, not just "some
//! error". The premise control strips a program full of modern syntax and requires every construct to
//! survive: that is what proves oxc's default options lower nothing, which the erasure comparison
//! depends on.
//!
//! `the_generated_corpus_agrees` is the gate itself. It reads the directory named by
//! `TYPEWRIGHT_CORPUS` (the generator's tests write it) and FAILS when the variable is missing: a
//! skipped gate would read as a pass. It reads the directory with `read_corpus`, the one reader; every other corpus
//! here is built in memory, under a directory that does not exist, and nothing is written.
//!
//! typewright-v1 TW-5.
//!
//! Revision History
//! - 2026-10-23T08:40:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-10-23T23:05:00Z @AI(typewright-v1 P2): a corpus pair now carries a `.digest` file (the generator's
//!   digest of its model), so the two fixtures that build a corpus by hand write one for `GOOD_*`; their
//!   assertions are unchanged. New: the digest check's own controls (a missing, stray or malformed digest
//!   is refused; the oracle's digest of each node kind equals the hand-derived grammar; a one-token tamper
//!   of each kind still parses but digests differently).
//! - 2026-11-18T12:55:00Z @AI(typewright-v1 TW-11 L10, on the owner's ruling (2026-11-18, "One neutral word")): `GOOD_DIGEST` re-pinned from `(ty dom Event)` to `(ty name Event)`; nothing else changed.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1, the security landing, on the owner's ruling "One reductive landing first"): one test, appended last: a raw U+2028 in either projection of a pair is refused by the corpus walk's raw-text scan, naming the pair and the projection.
//! - 2026-11-29T19:28:12Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): pin audit parse, erasure, annotation-only comparison and inventory.
//! - 2026-12-03T23:21:48Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Exercise field and decoder disagreement on a two-field interface.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:45:40Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `a_decoder_may_return_a_type_the_module_imports_with_import_type`, appended last: a decoder returns a type imported with `import type`, and a value import or no import is refused.
//! - 2026-12-31T04:17:20Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): the hand-built corpora are maps built in memory (`corpus`, appended last, in place of the `scratch` directory), `the_generated_corpus_agrees` reads the generated corpus with `read_corpus` before the check and takes its names from what it read, and every assertion is unchanged.

// The oracle's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` (`warn`) quiet for this test target.
extern crate html5ever as _;
extern crate markup5ever_rcdom as _;
extern crate oxc as _;
extern crate thiserror as _;

/// A good pair: a listener with a parameter annotation and a `void` return, then the same program
/// with those two annotations erased.
const GOOD_TS: &str = "(function () {\n  document.addEventListener('ended', (event: Event): void => {\n    const target = event.target;\n    if (!(target instanceof HTMLVideoElement)) {\n      return;\n    }\n    target.muted = true;\n  }, true);\n})();\n";
const GOOD_JS: &str = "(function () {\n  document.addEventListener('ended', (event) => {\n    const target = event.target;\n    if (!(target instanceof HTMLVideoElement)) {\n      return;\n    }\n    target.muted = true;\n  }, true);\n})();\n";

/// The model digests of the good pair, as the generator would write them (`ts <digest>`, `js <digest>`),
/// derived by hand from the digest grammar for the program above, not copied from any output.
const GOOD_DIGEST: &str = "ts (program (iife (expr (call (member (name document) addEventListener) (str \"ended\") (arrow (params (bind event (ty name Event))) (returns (ty void)) (body (const (bind target) (member (name event) target)) (if (unary not (binary instanceof (name target) (name HTMLVideoElement))) (then (return))) (expr (assign (member (name target) muted) (bool true))))) (bool true)))))\njs (program (iife (expr (call (member (name document) addEventListener) (str \"ended\") (arrow (params (bind event)) (body (const (bind target) (member (name event) target)) (if (unary not (binary instanceof (name target) (name HTMLVideoElement))) (then (return))) (expr (assign (member (name target) muted) (bool true))))) (bool true)))))\n";

#[test]
fn erasure_removes_only_types_so_an_unused_import_stays() {
  // Test: a module with an import nothing uses, printed identically in both projections, agrees; and a
  // `import type` is the only import the strip removes.
  // Justification: the generator's contract is that the JavaScript is the TypeScript with its TYPES
  // removed. oxc's default strip also elides imports never used as values (TypeScript's import elision),
  // which would make a correct pair that keeps `import { c } from 'a'` read as a mismatch. Found by the
  // generated-program corpus (`p001.module`); the strip now removes type imports only.
  let kept = "import { c, b } from 'a';\nimport {} from 'x';\nimport 'y';\n";
  std::assert!(
    typewright_oracle::check_pair::check_pair(
      kept,
      kept,
      typewright_oracle::source_kind::SourceKind::Module
    )
    .is_ok()
  );
  let with_type_import = "import type { T } from 'a';\nimport 'y';\n";
  let without = "import 'y';\n";
  std::assert!(
    typewright_oracle::check_pair::check_pair(
      with_type_import,
      without,
      typewright_oracle::source_kind::SourceKind::Module
    )
    .is_ok(),
    "a type-only import must still be erased"
  );
}

#[test]
fn a_good_pair_agrees() {
  // Test: the oracle accepts a correct pair.
  // Justification: the controls below mean nothing if the oracle also refuses good input.
  std::assert!(
    typewright_oracle::check_pair::check_pair(
      GOOD_TS,
      GOOD_JS,
      typewright_oracle::source_kind::SourceKind::Classic
    )
    .is_ok()
  );
}

#[test]
fn a_one_byte_change_in_the_javascript_is_a_mismatch() {
  // Test: changing one character of a string in the JavaScript makes the erasure comparison fail.
  // Justification: the erasure oracle must be able to see a printer or erasure bug that changes a
  // literal and nothing else.
  let tampered = GOOD_JS.replace("'ended'", "'endeD'");
  let verdict = typewright_oracle::check_pair::check_pair(
    GOOD_TS,
    &tampered,
    typewright_oracle::source_kind::SourceKind::Classic,
  );
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Mismatch { .. })
    ),
    "expected Mismatch, got {verdict:?}"
  );
}

#[test]
fn a_dropped_statement_in_the_javascript_is_a_mismatch() {
  // Test: a JavaScript missing one statement the TypeScript has fails the comparison.
  // Justification: the realistic erasure bug is a lost statement, not a changed character.
  let tampered = GOOD_JS.replace("    target.muted = true;\n", "");
  let verdict = typewright_oracle::check_pair::check_pair(
    GOOD_TS,
    &tampered,
    typewright_oracle::source_kind::SourceKind::Classic,
  );
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Mismatch { .. })
    ),
    "expected Mismatch, got {verdict:?}"
  );
}

#[test]
fn a_broken_typescript_is_a_typescript_parse_error() {
  // Test: removing a closing parenthesis from the TypeScript is refused as a TypeScript parse error.
  // Justification: the parse-back check must catch a printer that emits an unbalanced program.
  let tampered = GOOD_TS.replace("}, true);", "}, true;");
  let verdict = typewright_oracle::check_pair::check_pair(
    &tampered,
    GOOD_JS,
    typewright_oracle::source_kind::SourceKind::Classic,
  );
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Parse {
        language: typewright_oracle::language::Language::TypeScript,
        ..
      })
    ),
    "expected a TypeScript Parse error, got {verdict:?}"
  );
}

#[test]
fn an_annotation_left_in_the_javascript_is_a_javascript_parse_error() {
  // Test: handing the TypeScript text as the JavaScript is refused as a JavaScript parse error.
  // Justification: an erasure that forgot to remove an annotation produces exactly this file, and the
  // JavaScript grammar must reject it.
  let verdict = typewright_oracle::check_pair::check_pair(
    GOOD_TS,
    GOOD_TS,
    typewright_oracle::source_kind::SourceKind::Classic,
  );
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Parse {
        language: typewright_oracle::language::Language::JavaScript,
        ..
      })
    ),
    "expected a JavaScript Parse error, got {verdict:?}"
  );
}

#[test]
fn an_early_error_that_parses_is_still_refused() {
  // Test: `const a = 1; const a = 2;` parses but is a redeclaration; the semantic pass refuses it.
  // Justification: proves the early-error checks are switched on, so a printer that emits a duplicate
  // declaration cannot pass on syntax alone.
  let verdict = typewright_oracle::parse_clean::parse_clean(
    "const a = 1;\nconst a = 2;\n",
    typewright_oracle::language::Language::JavaScript,
    typewright_oracle::source_kind::SourceKind::Classic,
  );
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Parse { .. })
    ),
    "expected Parse, got {verdict:?}"
  );
}

#[test]
fn the_strip_lowers_no_syntax_the_javascript_keeps()
-> std::result::Result<(), typewright_oracle::oracle_error::OracleError> {
  // Test: stripping a program with an arrow function, optional chaining, nullish coalescing and a
  // class field leaves every one of them in the output.
  // Justification: the erasure comparison is only honest if oxc's default options remove types and
  // nothing else; a default that lowered ES syntax would make every correct pair read as a mismatch.
  let erased = typewright_oracle::erase::erase(
    "const f = (a: number): number => a ?? 1;\nconst g = f(2)?.toString();\nclass K { x = 1; }\n",
    typewright_oracle::source_kind::SourceKind::Classic,
  )?;
  for construct in ["=>", "??", "?.", "x = 1"] {
    std::assert!(
      erased.contains(construct),
      "the strip removed `{construct}`:\n{erased}"
    );
  }
  std::assert!(
    !erased.contains(": number"),
    "an annotation survived:\n{erased}"
  );
  std::result::Result::Ok(())
}

#[test]
fn an_empty_corpus_is_a_failure() {
  // Test: a directory with no files is refused, not passed.
  // Justification: a gate that passes on nothing is no gate; a generator that stopped emitting would
  // otherwise turn the whole oracle green.
  let directory = std::path::Path::new("corpus");
  let verdict = typewright_oracle::corpus::check_corpus(directory, &corpus(directory, &[]));
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::EmptyCorpus { .. })
    ),
    "expected EmptyCorpus, got {verdict:?}"
  );
}

#[test]
fn a_ts_without_its_js_is_a_failure() {
  // Test: a `.ts` with no `.js` beside it is refused.
  // Justification: an unpaired file is a pair that escaped checking.
  let directory = std::path::Path::new("corpus");
  let files = corpus(directory, &[("x.classic.ts", GOOD_TS)]);
  let verdict = typewright_oracle::corpus::check_corpus(directory, &files);
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Corpus { .. })
    ),
    "expected Corpus, got {verdict:?}"
  );
}

#[test]
fn a_js_without_its_ts_is_a_failure() {
  // Test: a `.js` with no `.ts` beside it is refused.
  // Justification: the reverse escape: a JavaScript nobody compared with a TypeScript.
  let directory = std::path::Path::new("corpus");
  let files = corpus(directory, &[("x.classic.js", GOOD_JS)]);
  let verdict = typewright_oracle::corpus::check_corpus(directory, &files);
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Corpus { .. })
    ),
    "expected Corpus, got {verdict:?}"
  );
}

#[test]
fn an_unknown_kind_label_is_a_failure() {
  // Test: `x.weird.ts` is refused rather than checked under a default kind.
  // Justification: guessing the grammar would accept programs under a grammar the generator never chose.
  let directory = std::path::Path::new("corpus");
  let files = corpus(
    directory,
    &[("x.weird.ts", GOOD_TS), ("x.weird.js", GOOD_JS)],
  );
  let verdict = typewright_oracle::corpus::check_corpus(directory, &files);
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Corpus { .. })
    ),
    "expected Corpus, got {verdict:?}"
  );
}

#[test]
fn a_stray_file_is_a_failure() {
  // Test: a file that is neither `.ts` nor `.js` makes the corpus invalid.
  // Justification: a silently ignored file could be a pair in a spelling the reader does not know.
  let directory = std::path::Path::new("corpus");
  let files = corpus(
    directory,
    &[
      ("x.classic.ts", GOOD_TS),
      ("x.classic.js", GOOD_JS),
      ("notes.txt", "stray"),
    ],
  );
  let verdict = typewright_oracle::corpus::check_corpus(directory, &files);
  std::assert!(
    std::matches!(
      verdict,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Corpus { .. })
    ),
    "expected Corpus, got {verdict:?}"
  );
}

#[test]
fn a_good_corpus_passes_and_counts_its_pairs() {
  // Test: two good pairs in one directory are both checked and counted.
  // Justification: the count is what the gate asserts on, so it must be the number of pairs checked.
  let directory = std::path::Path::new("corpus");
  let mut files = corpus(directory, &[]);
  for name in ["a.classic", "b.classic"] {
    files.extend(corpus(
      directory,
      &[
        (&[name, ".ts"].concat(), GOOD_TS),
        (&[name, ".js"].concat(), GOOD_JS),
        (&[name, ".digest"].concat(), GOOD_DIGEST),
      ],
    ));
  }
  let verdict = typewright_oracle::corpus::check_corpus(directory, &files);
  std::assert!(
    std::matches!(verdict, std::result::Result::Ok(2)),
    "expected Ok(2), got {verdict:?}"
  );
}

#[test]
fn a_tampered_pair_in_a_corpus_names_the_pair() {
  // Test: a corpus holding one good and one tampered pair is refused, and the refusal names the
  // tampered pair's stem.
  // Justification: a refusal that does not say which pair failed cannot be acted on.
  let directory = std::path::Path::new("corpus");
  let files = corpus(
    directory,
    &[
      ("good.classic.ts", GOOD_TS),
      ("good.classic.js", GOOD_JS),
      ("good.classic.digest", GOOD_DIGEST),
      ("bad.classic.digest", GOOD_DIGEST),
      ("bad.classic.ts", GOOD_TS),
      ("bad.classic.js", &GOOD_JS.replace("'ended'", "'endeD'")),
    ],
  );
  let verdict = typewright_oracle::corpus::check_corpus(directory, &files);
  match verdict {
    std::result::Result::Err(typewright_oracle::oracle_error::OracleError::InPair {
      pair,
      source,
    }) => {
      std::assert_eq!(pair, "bad.classic");
      std::assert!(std::matches!(
        *source,
        typewright_oracle::oracle_error::OracleError::Mismatch { .. }
      ));
    }
    other => std::panic!("expected InPair(bad.classic, Mismatch), got {other:?}"),
  }
}

#[test]
fn the_generated_corpus_agrees()
-> std::result::Result<(), typewright_oracle::oracle_error::OracleError> {
  // Test: every pair the generator's tests emitted passes the oracle, and the two golden fixtures are
  // among them.
  // Justification: this is the gate. The generator's bytes, not hand-written ones, are what must agree
  // under an implementation that did not write them. It fails when the variable is missing, because a
  // skipped gate would read as a pass.
  let directory = std::env::var("TYPEWRIGHT_CORPUS").expect(
    "TYPEWRIGHT_CORPUS must name the corpus directory the generator's tests wrote (typewright-gate.sh oracle sets it)",
  );
  let files = typewright_oracle::read_corpus::read_corpus(std::path::Path::new(&directory))?;
  let checked = typewright_oracle::corpus::check_corpus(std::path::Path::new(&directory), &files)?;
  std::println!("corpus: {checked} pair(s) verified in {directory}");
  std::assert!(
    checked >= 3,
    "the corpus must hold the click handler (classic and module) and the listeners, found {checked}"
  );
  // Both grammars must have been exercised: a corpus that lost its module pair would still pass a count.
  let names: std::vec::Vec<std::string::String> = files
    .keys()
    .map(|path| {
      path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
    })
    .collect();
  for needed in [
    "click.classic.ts",
    "click.module.ts",
    "listeners.classic.ts",
  ] {
    std::assert!(
      names.iter().any(|name| name == needed),
      "the corpus lost {needed}: {names:?}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn the_module_grammar_is_stricter_than_the_classic_one() {
  // Test: a legacy octal literal parses as a classic script and is refused as a module.
  // Justification: proves the module path is a DIFFERENT grammar, not the classic one under another
  // label. Without this, a module pair passing the oracle would show only that the classic grammar
  // accepted it.
  let source = "var mask = 010;\n";
  let classic = typewright_oracle::parse_clean::parse_clean(
    source,
    typewright_oracle::language::Language::JavaScript,
    typewright_oracle::source_kind::SourceKind::Classic,
  );
  std::assert!(classic.is_ok(), "classic must accept it, got {classic:?}");
  let module = typewright_oracle::parse_clean::parse_clean(
    source,
    typewright_oracle::language::Language::JavaScript,
    typewright_oracle::source_kind::SourceKind::Module,
  );
  std::assert!(
    std::matches!(
      module,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Parse { .. })
    ),
    "module must refuse it, got {module:?}"
  );
}

#[test]
fn the_typescript_module_grammar_is_stricter_too() {
  // Test: the same octal literal is accepted in a classic TypeScript script and refused in a TypeScript
  // module.
  // Justification: the TypeScript projection takes a different grammar path in `Language::source_type`
  // than the JavaScript one, so it needs its own control.
  let source = "var mask: number = 010;\n";
  let classic = typewright_oracle::parse_clean::parse_clean(
    source,
    typewright_oracle::language::Language::TypeScript,
    typewright_oracle::source_kind::SourceKind::Classic,
  );
  std::assert!(classic.is_ok(), "classic must accept it, got {classic:?}");
  let module = typewright_oracle::parse_clean::parse_clean(
    source,
    typewright_oracle::language::Language::TypeScript,
    typewright_oracle::source_kind::SourceKind::Module,
  );
  std::assert!(
    std::matches!(
      module,
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Parse { .. })
    ),
    "module must refuse it, got {module:?}"
  );
}

#[test]
fn a_raw_line_separator_in_either_projection_is_refused_naming_the_pair() {
  // Test: the good pair with a raw U+2028 for the space before its function's body, in the JavaScript only and then
  // in the TypeScript only, is refused inside `InPair` naming the pair, as that separator in that projection at
  // byte 12; both texts still parse, erase alike and digest as the model.
  // Justification: oxc re-prints each text and the digest reads its structure, so a separator or a hazard a printer
  // let through raw passes every other check; the walk must scan each projection's text as it was written.
  let raw = |text: &str| text.replacen(") {", ")\u{2028}{", 1);
  for (name, typescript, javascript, language) in [
    (
      "oracle-raw-javascript",
      std::string::String::from(GOOD_TS),
      raw(GOOD_JS),
      typewright_oracle::language::Language::JavaScript,
    ),
    (
      "oracle-raw-typescript",
      raw(GOOD_TS),
      std::string::String::from(GOOD_JS),
      typewright_oracle::language::Language::TypeScript,
    ),
  ] {
    let directory = std::path::Path::new("corpus");
    let files = corpus(
      directory,
      &[
        ("raw.classic.ts", &typescript),
        ("raw.classic.js", &javascript),
        ("raw.classic.digest", GOOD_DIGEST),
      ],
    );
    match typewright_oracle::corpus::check_corpus(directory, &files) {
      std::result::Result::Err(typewright_oracle::oracle_error::OracleError::InPair {
        pair,
        source,
      }) => {
        std::assert_eq!(pair, "raw.classic", "{name}");
        std::assert!(
          std::matches!(
            *source,
            typewright_oracle::oracle_error::OracleError::RawHazard {
              hazard: "\u{2028}",
              language: projection,
              offset: 12,
            } if projection == language
          ),
          "{name}: {source:?}"
        );
      }
      other => std::panic!("{name}: expected InPair(raw.classic, RawHazard), got {other:?}"),
    }
  }
}

#[test]
fn every_generated_script_has_an_audit_sibling()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: every generated JavaScript stem has the audit file, even if a writer dropped all of them.
  // Justification: pair-only historical fixtures are accepted by the reader.
  let directory = std::env::var("TYPEWRIGHT_CORPUS")?;
  let mut count = 0;
  for entry in std::fs::read_dir(directory)? {
    let path = entry?.path();
    if path.extension() == Some(std::ffi::OsStr::new("js")) {
      std::assert!(
        path.with_extension("audit.ts").is_file(),
        "missing audit sibling of {}",
        path.display()
      );
      count += 1;
    }
  }
  std::assert!(count > 0);
  Ok(())
}

#[test]
fn audit_compares_only_executable_annotation_slots()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: add annotations to executable slots, then independently change an erased declaration,
  // an assertion, runtime syntax outside the digest vocabulary, and the audit grammar.
  // Justification: erasure and the annotation-insensitive TypeScript digest catch different edits.
  let dir = std::path::Path::new("corpus");
  let ts = "import type { T } from './types'; export type Id = number; const { n } = { n: -(1 as number) }; const big = 1n; function f(a) { return a as Id; } class C { x = 1; }";
  let js = "const { n } = { n: -1 }; const big = 1n; function f(a) { return a; } class C { x = 1; } export {};";
  let audit = "import type { T } from './types'; export type Id = number; const { n }: { n: number } = { n: -(1 as number) }; const big: bigint = 1n; function f(a: number): number { return a as Id; } class C { x: number = 1; }";
  let kind = typewright_oracle::source_kind::SourceKind::Module;
  let ts_digest =
    typewright_oracle::digest::digest(ts, typewright_oracle::language::Language::TypeScript, kind)?;
  let js_digest =
    typewright_oracle::digest::digest(js, typewright_oracle::language::Language::JavaScript, kind)?;
  let mut files = corpus(
    dir,
    &[
      ("slots.module.ts", ts),
      ("slots.module.js", js),
      (
        "slots.module.digest",
        &std::format!("ts {ts_digest}\njs {js_digest}\n"),
      ),
    ],
  );
  let path = dir.join("slots.module.audit.ts");
  files.insert(path.clone(), std::string::String::from(audit));
  std::assert_eq!(typewright_oracle::corpus::check_corpus(dir, &files)?, 1);
  for bad in [
    audit.replace("Id = number", "Id = string"),
    audit.replace("as Id", "as string"),
    audit.replace("1n", "2n"),
    audit.replace("a: number", "a: ;"),
  ] {
    files.insert(path.clone(), bad);
    std::assert!(typewright_oracle::corpus::check_corpus(dir, &files).is_err());
  }
  files.insert(path, std::string::String::from(audit));
  files.insert(
    dir.join("other.module.audit.ts"),
    std::string::String::from(audit),
  );
  std::assert!(typewright_oracle::corpus::check_corpus(dir, &files).is_err());
  Ok(())
}

#[test]
fn audit_erasure_keeps_the_raw_javascript_digest()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the normalized pair agrees but the two import forms have distinct raw AST digests.
  // Justification: normalization folds an empty named import to an import for effect.
  let dir = std::path::Path::new("corpus");
  let ts = "import {} from './data';";
  let js = "import './data';";
  let kind = typewright_oracle::source_kind::SourceKind::Module;
  let ts_digest =
    typewright_oracle::digest::digest(ts, typewright_oracle::language::Language::TypeScript, kind)?;
  let js_digest =
    typewright_oracle::digest::digest(js, typewright_oracle::language::Language::JavaScript, kind)?;
  let mut files = corpus(
    dir,
    &[
      ("shape.module.ts", ts),
      ("shape.module.js", js),
      (
        "shape.module.digest",
        &std::format!("ts {ts_digest}\njs {js_digest}\n"),
      ),
    ],
  );
  std::assert_eq!(typewright_oracle::corpus::check_corpus(dir, &files)?, 1);
  files.insert(
    dir.join("shape.module.audit.ts"),
    std::string::String::from(ts),
  );
  std::assert!(typewright_oracle::corpus::check_corpus(dir, &files).is_err());
  Ok(())
}

#[test]
fn audit_modes_preserve_the_full_expression_digest() {
  // Test: a standalone expression still digests both a typed parameter and its return.
  // Justification: the Svelte reader shares the sink with the audit digest.
  let digest = typewright_oracle::digest::expression_digest(
    "(x: number): number => x",
    typewright_oracle::language::Language::TypeScript,
  )
  .unwrap();
  std::assert_eq!(
    digest,
    "(valuearrow (params (bind x (ty number))) (returns (ty number)) (name x))"
  );
}

#[test]
fn every_interface_field_must_decode_its_own_wire_value_at_its_declared_type() {
  let source = r#"(function () {
    interface Packet { text: string; count: number }
    const typewright$decode$string = (value: unknown, at: string): string => String(value);
    const typewright$decode$number = (value: unknown, at: string): number => Number(value);
    const typewright$decode$Packet = (value: unknown): Packet => value ? {
      text: typewright$decode$string(Object.prototype.hasOwnProperty.call(value, 'text') && 'text' in value ? value.text : undefined),
      count: typewright$decode$number(Object.prototype.hasOwnProperty.call(value, 'count') && 'count' in value ? value.count : undefined)
    } : fail();
  })();"#;
  let check = |text: &str| {
    typewright_oracle::parse_clean::parse_clean(
      text,
      typewright_oracle::language::Language::TypeScript,
      typewright_oracle::source_kind::SourceKind::Classic,
    )
  };
  assert!(check(source).is_ok());
  assert!(matches!(
    check("promise.then(typewright$decode$Missing);"),
    Err(typewright_oracle::oracle_error::OracleError::Decoder { .. })
  ));
  for (before, after) in [
    ("interface Packet", "interface Other"),
    ("): Packet =>", "): Other =>"),
    ("count: number }", "count: string }"),
    ("text: string; count: number", "count: number"),
    ("count: number }", "count: number; missing: number }"),
    ("text: typewright$", "extra: typewright$"),
    ("value.count :", "value.text :"),
    ("'count' in value", "'text' in value"),
    ("call(value, 'text')", "call(value, 'count')"),
    (
      "count: typewright$decode$number",
      "count: typewright$decode$string",
    ),
    ("const typewright$decode$string", "const removed"),
  ] {
    assert!(
      matches!(
        check(&source.replace(before, after)),
        Err(typewright_oracle::oracle_error::OracleError::Decoder { .. })
      ),
      "{before}"
    );
  }
}

#[test]
fn a_decoder_may_return_a_type_the_module_imports_with_import_type() {
  // Test: a module whose decoder returns `Page`, imported with `import type` from ts-rs's bindings, is clean; the
  // same module with a value import, or with no import, is a decoder disagreement.
  // Justification: the ts-rs integration (the owner's ruling "Build option A (Recommended)") imports shared
  // declarations instead of declaring them; the shape is ts-rs's, checked against the serde trace by the generator,
  // so the oracle checks the name, and only a type import declares a type.
  let source = r#"import type { Page } from './bindings/Page';
(function () {
  const typewright$fail = (at: string) => {
    throw new TypeError(at);
  };
  const typewright$decode$Page = (value: unknown): Page => typeof value === 'object' && value !== null ? { items: [] } : typewright$fail('Page');
})();
"#;
  let check = |text: &str| {
    typewright_oracle::parse_clean::parse_clean(
      text,
      typewright_oracle::language::Language::TypeScript,
      typewright_oracle::source_kind::SourceKind::Module,
    )
  };
  assert!(check(source).is_ok(), "{:?}", check(source));
  for (before, after) in [
    ("import type { Page }", "import { Page }"),
    ("import type { Page } from './bindings/Page';\n", ""),
  ] {
    assert!(
      matches!(
        check(&source.replace(before, after)),
        Err(typewright_oracle::oracle_error::OracleError::Decoder { .. })
      ),
      "{before}"
    );
  }
}

/// The corpus of `directory` holding `files` (each name with its text), keyed by full path as `read_corpus` keys a
/// directory it reads; it is built in memory, and `directory` need not exist.
fn corpus(
  directory: &std::path::Path,
  files: &[(&str, &str)],
) -> std::collections::BTreeMap<std::path::PathBuf, std::string::String> {
  files
    .iter()
    .map(|(name, text)| (directory.join(name), std::string::String::from(*text)))
    .collect()
}

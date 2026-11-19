//! The third typed specimen end to end: a handler built from `Ex::strict_eq` and `Ex::and`, pinned in both
//! projections.
//!
//! GENERIC FIXTURE ONLY (SQUILLO_BOOK ch15 §478). The program is `typewright::examples::primary_click_gate`,
//! shared with the Boa harness, which EXECUTES it (`harness/tests/vectors.rs`). The pinned text was read
//! against the program it should print before it was pinned, not blessed from the output.
//!
//! Revision History
//! - 2026-10-23T15:56:26Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-15T05:30:00Z @AI(PRD-875-EXT TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-19T15:56:14Z @AI(PRD-875-EXT, the Rust front end, on Scott's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate hexser as _;
extern crate proptest as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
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

mod corpus;

type Built = std::result::Result<
  typewright::domain::ts_module::module::TsModule,
  typewright::error::build_error::BuildError,
>;

/// The handler's TypeScript projection, byte for byte.
const GATE_TS: &str = r#"(function () {
  const MEDIA = '[data-role="media"] video';
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const found = document.querySelector(MEDIA);
    if (event.button === 0 && target.contains(found)) {
      if (!(found instanceof HTMLVideoElement)) {
        return;
      }
      found.muted = true;
    }
  }, true);
})();
"#;

fn gate() -> Built {
  typewright::examples::primary_click_gate::primary_click_gate(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
  )
}

#[test]
fn the_gate_prints_its_pinned_typescript()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: the program built only through the typed API prints the pinned TypeScript.
  // Justification: `event.button === 0 && target.contains(found)` is the one place the library's own
  // `strict_eq` and `and` appear in a whole program; their operators and the absence of needless
  // parentheses (`===` binds tighter than `&&`) are pinned here.
  let artifact = typewright::domain::compile_native::compile_native(&gate()?);
  std::assert_eq!(artifact.ts(), GATE_TS);
  std::result::Result::Ok(())
}

#[test]
fn the_javascript_is_the_typescript_minus_its_two_annotations()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: erasing the listener parameter's annotation and the `void` return gives exactly the JavaScript.
  // Justification: the erasure invariant, on a program that uses the two operators.
  let artifact = typewright::domain::compile_native::compile_native(&gate()?);
  let erased = artifact
    .ts()
    .replace("(event: MouseEvent): void =>", "(event) =>");
  std::assert_eq!(artifact.js(), erased);
  std::assert!(!artifact.js().contains("MouseEvent"));
  std::assert!(!artifact.js().contains(": void"));
  std::result::Result::Ok(())
}

#[test]
fn building_twice_prints_the_same_bytes()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: two builds are equal modules.
  // Justification: deterministic generation: no id or counter reaches the output.
  std::assert_eq!(gate()?, gate()?);
  std::result::Result::Ok(())
}

#[test]
fn the_gate_is_emitted_as_a_corpus_pair_with_the_generators_own_bytes()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the corpus pair on disk holds exactly the artifact's two projections.
  // Justification: the independent oxc oracle reads these files and nothing else.
  let module = gate()?;
  let artifact = typewright::domain::compile_native::compile_native(&module);
  let (typescript, javascript) = corpus::emit("gate", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

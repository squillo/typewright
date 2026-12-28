//! The third typed specimen end to end: a handler built from `Ex::strict_eq` and `Ex::and`, pinned in both
//! projections.
//!
//! GENERIC FIXTURE ONLY (the design book ch15 §478). The program is `typewright::examples::primary_click_gate`,
//! shared with the Boa harness, which EXECUTES it (`harness/tests/vectors.rs`). The pinned text was read
//! against the program it should print before it was pinned, not blessed from the output.
//!
//! Revision History
//! - 2026-10-23T15:56:26Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/typed_primary_gate.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`); no test body or expected value changes otherwise.
//! - 2026-11-29T21:47:31Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): the gate pair is written by `corpus_typed::emit_typed`, labelled as a typed-layer stem. No expected value changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

type Built = std::result::Result<
  typewright::rust::program::Program,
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
  let artifact = typewright::domain::compile_native::compile_native(gate()?.module());
  std::assert_eq!(artifact.ts(), GATE_TS);
  std::result::Result::Ok(())
}

#[test]
fn the_javascript_is_the_typescript_minus_its_two_annotations()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: erasing the listener parameter's annotation and the `void` return gives exactly the JavaScript.
  // Justification: the erasure invariant, on a program that uses the two operators.
  let artifact = typewright::domain::compile_native::compile_native(gate()?.module());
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
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let (typescript, javascript) = crate::corpus_typed::emit_typed("gate", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

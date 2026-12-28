//! Forward functions inside a nested block: the program of `tests/fixtures/nested_forward.rs`, a forward pair in an
//! `if` and a forward in an arrow's body, byte-pinned in both projections and its audit projection, printed the same
//! as a classic script and as a module, and written to the corpus as both with its typed-layer label, so the oracle and
//! the strict TypeScript check read it under each grammar. The harness runs the same program in both modes
//! (`harness/tests/suite/vectors.rs::a_forward_in_an_if_or_an_arrow_runs_the_same_as_a_classic_script_and_as_a_module`).
//!
//! Revision History
//! - 2026-12-14T13:10:19Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Allow it, prove at run (Recommended)"): NEW.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's rulings "Spell all (Recommended)" and "Yes, audit only (Recommended)"): `PRINTED_AUDIT` re-cut: the audit projection annotates `count`, a function, `(a: number) => number`, since every marker is spelled; the TypeScript and JavaScript pins are unchanged.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

#[path = "../fixtures/nested_forward.rs"]
mod nested_forward;

/// The TypeScript projection of the program.
const PRINTED_TS: &str = "(function () {\n  if (true) {\n    function ping(depth: number): string {\n      return depth === 0 ? 'end' : 'ping>' + pong(depth);\n    }\n    function pong(depth: number): string {\n      return 'pong>' + ping(depth + -1);\n    }\n    const inner = pong(2);\n  }\n  const count = (from: number): number => {\n    function down(n: number): number {\n      return n === 0 ? 0 : down(n + -1) + 1;\n    }\n    return down(from);\n  };\n  const steps = count(3);\n})();\n";

/// The JavaScript projection: the TypeScript with each parameter's and each return's annotation erased.
const PRINTED_JS: &str = "(function () {\n  if (true) {\n    function ping(depth) {\n      return depth === 0 ? 'end' : 'ping>' + pong(depth);\n    }\n    function pong(depth) {\n      return 'pong>' + ping(depth + -1);\n    }\n    const inner = pong(2);\n  }\n  const count = (from) => {\n    function down(n) {\n      return n === 0 ? 0 : down(n + -1) + 1;\n    }\n    return down(from);\n  };\n  const steps = count(3);\n})();\n";

/// The audit projection: the TypeScript with `inner` and `steps` annotated (a `const` holding an arrow keeps its own).
const PRINTED_AUDIT: &str = "(function () {\n  if (true) {\n    function ping(depth: number): string {\n      return depth === 0 ? 'end' : 'ping>' + pong(depth);\n    }\n    function pong(depth: number): string {\n      return 'pong>' + ping(depth + -1);\n    }\n    const inner: string = pong(2);\n  }\n  const count: (a: number) => number = (from: number): number => {\n    function down(n: number): number {\n      return n === 0 ? 0 : down(n + -1) + 1;\n    }\n    return down(from);\n  };\n  const steps: number = count(3);\n})();\n";

#[test]
fn forwards_in_an_if_and_an_arrow_print_in_their_blocks_alike_in_both_kinds_and_are_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the `if`'s block holds `ping` and `pong` as declarations, the inner one first, then the call kept in
  // `inner`; the arrow's block body holds `down` and then `return down(from);`; the JavaScript erases only the
  // annotations; the module prints the same bytes as the classic script; and each corpus pair is the pair compiled.
  // Justification: the declarations print where their forward stood, so a classic script and a module read the same
  // text, under sloppy and strict grammar; the oracle and the pinned TypeScript compiler check both pairs independently.
  let classic =
    nested_forward::program(typewright::domain::artifact::script_kind::ScriptKind::Classic)?;
  let artifact = typewright::domain::compile_native::compile_native(classic.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  std::assert_eq!(artifact.audit_ts(), PRINTED_AUDIT);
  let module =
    nested_forward::program(typewright::domain::artifact::script_kind::ScriptKind::Module)?;
  let strict = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    strict.kind(),
    typewright::domain::artifact::script_kind::ScriptKind::Module
  );
  std::assert_eq!(strict.ts(), PRINTED_TS);
  std::assert_eq!(strict.js(), PRINTED_JS);
  for (program, printed) in [(&classic, &artifact), (&module, &strict)] {
    let (typescript, javascript) =
      crate::corpus_typed::emit_typed("typed_nested_forward", program.module())?;
    std::assert_eq!(std::fs::read_to_string(&typescript)?, printed.ts());
    std::assert_eq!(std::fs::read_to_string(&javascript)?, printed.js());
  }
  std::result::Result::Ok(())
}

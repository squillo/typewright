//! Mutually recursive top-level functions through forward handles (G20): the three-function cycle of
//! `tests/fixtures/forward_cycle.rs`, byte-pinned in both projections and its audit projection, and written to the
//! corpus with its typed-layer label for the oracle. The harness runs the same program
//! (`harness/tests/suite/vectors.rs::a_three_function_cycle_runs_to_its_depth_and_stops`).
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

#[path = "../fixtures/forward_cycle.rs"]
mod forward_cycle;

/// The TypeScript projection of the cycle.
const PRINTED_TS: &str = "(function () {\n  function ping(depth: number): string {\n    return depth === 0 ? 'end' : 'ping>' + pong(depth);\n  }\n  function pong(depth: number): string {\n    return 'pong>' + pang(depth);\n  }\n  function pang(depth: number): string {\n    return 'pang>' + ping(depth + -1);\n  }\n  const trail = ping(2);\n  const tail = pang(1);\n})();\n";

/// The JavaScript projection: the TypeScript with each parameter's and each return's annotation erased.
const PRINTED_JS: &str = "(function () {\n  function ping(depth) {\n    return depth === 0 ? 'end' : 'ping>' + pong(depth);\n  }\n  function pong(depth) {\n    return 'pong>' + pang(depth);\n  }\n  function pang(depth) {\n    return 'pang>' + ping(depth + -1);\n  }\n  const trail = ping(2);\n  const tail = pang(1);\n})();\n";

#[test]
fn a_three_function_cycle_prints_hoisted_declarations_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the cycle prints three `function` declarations in the order they were defined, `ping` and `pong` calling
  // functions defined after them, and the two calls after the last definition; the JavaScript erases only the
  // annotations; the audit projection types each `const` as a string; the corpus pair is the pair compiled.
  // Justification: the declarations' hoisting is what lets `ping` call `pong` before `pong`'s line, and the calls
  // stand after every definition, where `define` lets code run; the oracle and the pinned TypeScript compiler check the
  // written pair independently.
  let module = forward_cycle::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  std::assert_eq!(
    artifact.audit_ts(),
    PRINTED_TS
      .replace("const trail =", "const trail: string =")
      .replace("const tail =", "const tail: string =")
  );
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_forward_cycle", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}

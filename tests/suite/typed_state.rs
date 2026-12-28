//! A state record of every field kind the STC content script keeps (G21): the program of
//! `tests/fixtures/state_session.rs`, byte-pinned in both projections and written to the corpus with its typed-layer
//! label for the oracle. The harness runs the same program
//! (`harness/tests/suite/vectors.rs::a_state_record_is_written_in_place_by_an_arrow_and_read_back`).
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

#[path = "../fixtures/state_session.rs"]
mod state_session;

/// The TypeScript projection: the page's interface, which the record's `page` field names; the `const` annotated with
/// the object type of the fields; the arrow's parameter annotated with the same type.
const PRINTED_TS: &str = "(function () {\n  interface Page {\n    title: string;\n  }\n  const session: { url: string; active: boolean; count: number; label: string | null; tags: string[]; timer: number; shim: { run: (a: string) => string } | null; page: Page | null } = { url: '/home', active: true, count: 0, label: null, tags: ['home'], timer: 0, shim: null, page: null };\n  const touch = (tab: { url: string; active: boolean; count: number; label: string | null; tags: string[]; timer: number; shim: { run: (a: string) => string } | null; page: Page | null }): void => {\n    tab.count = tab.count + 1;\n    tab.label = 'seen';\n    tab.active = false;\n    tab.url = tab.url + '#';\n    tab.tags.push('seen');\n    const seenCount = tab.count;\n  };\n  touch(session);\n  touch(session);\n  const count = session.count;\n  const label = session.label;\n  const active = session.active;\n  const url = session.url;\n  const tags = session.tags;\n  const page = session.page;\n  const timer = session.timer;\n})();\n";

/// The JavaScript projection: the TypeScript with the interface and every annotation erased.
const PRINTED_JS: &str = "(function () {\n  const session = { url: '/home', active: true, count: 0, label: null, tags: ['home'], timer: 0, shim: null, page: null };\n  const touch = (tab) => {\n    tab.count = tab.count + 1;\n    tab.label = 'seen';\n    tab.active = false;\n    tab.url = tab.url + '#';\n    tab.tags.push('seen');\n    const seenCount = tab.count;\n  };\n  touch(session);\n  touch(session);\n  const count = session.count;\n  const label = session.label;\n  const active = session.active;\n  const url = session.url;\n  const tags = session.tags;\n  const page = session.page;\n  const timer = session.timer;\n})();\n";

#[test]
fn a_state_record_prints_its_object_type_its_literal_and_its_writes_in_place_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the record's `const` is annotated with the object type of its eight fields, each spelled from its marker
  // (`string | null` for the label that starts `null`, `number` for the timer id, the namespace's object type and the
  // page's interface under `| null`); the literal gives every field in declaration order; the arrow's parameter has
  // the same type and its body writes four fields in place and pushes to the array field; each read after the calls
  // is a plain member read; the JavaScript erases the interface and the annotations; the corpus pair is the pair
  // compiled.
  // Justification: an unannotated `const` would type the label `null` and refuse the write of a string; the page's
  // interface must be declared where the record names it, or TypeScript would not find `Page`; the oracle and the
  // pinned TypeScript compiler check the written pair independently.
  let module = state_session::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_state_session", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}

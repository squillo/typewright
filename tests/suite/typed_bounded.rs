//! Bounded recursion and `slice` (G22): the programs of `tests/fixtures/bounded_recursion.rs` and
//! `tests/fixtures/array_slice.rs`, byte-pinned in both projections and written to the corpus with their typed-layer
//! label. The harness runs the same programs (`harness/tests/suite/vectors.rs`).
//!
//! Revision History
//! - 2026-12-10T14:05:45Z @AI(typewright-v1 G22 for the STC content script, on the owner's ruling "Bounded recursion"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

#[path = "../fixtures/bounded_recursion.rs"]
mod bounded_recursion;

#[path = "../fixtures/array_slice.rs"]
mod array_slice;

/// The TypeScript projection of the bounded walks.
const BOUNDED_TS: &str = "(function () {\n  const leaf = document.getElementById('leaf');\n  if (leaf === null) {\n    return;\n  }\n  const upper = document.getElementById('top');\n  if (upper === null) {\n    return;\n  }\n  const cursor: { node: ParentNode | null; hops: number } = { node: leaf, hops: 0 };\n  const queue = ['a'];\n  const visited = ['start'];\n  const fixed = ['x', 'y'];\n  function climb(depth: number): void {\n    if (depth === 0) {\n      return;\n    }\n    const node = cursor.node;\n    if (node === null) {\n      return;\n    }\n    cursor.node = node.parentNode;\n    cursor.hops = cursor.hops + 1;\n    climb(depth + -1);\n  }\n  function flood(head: number): void {\n    if (head === 4) {\n      return;\n    }\n    const item = queue[head];\n    if (item === undefined) {\n      return;\n    }\n    queue.push(item + '>');\n    flood(head + 1);\n  }\n  function scan(head: number): void {\n    if (head === 4) {\n      return;\n    }\n    const item = fixed[head];\n    if (item === undefined) {\n      return;\n    }\n    visited.push(item);\n    scan(head + 1);\n  }\n  climb(5);\n  const deep = cursor.hops;\n  cursor.node = upper;\n  cursor.hops = 0;\n  climb(5);\n  const shallow = cursor.hops;\n  flood(0);\n  scan(0);\n})();\n";

/// The JavaScript projection of the bounded walks: the TypeScript with every annotation erased.
const BOUNDED_JS: &str = "(function () {\n  const leaf = document.getElementById('leaf');\n  if (leaf === null) {\n    return;\n  }\n  const upper = document.getElementById('top');\n  if (upper === null) {\n    return;\n  }\n  const cursor = { node: leaf, hops: 0 };\n  const queue = ['a'];\n  const visited = ['start'];\n  const fixed = ['x', 'y'];\n  function climb(depth) {\n    if (depth === 0) {\n      return;\n    }\n    const node = cursor.node;\n    if (node === null) {\n      return;\n    }\n    cursor.node = node.parentNode;\n    cursor.hops = cursor.hops + 1;\n    climb(depth + -1);\n  }\n  function flood(head) {\n    if (head === 4) {\n      return;\n    }\n    const item = queue[head];\n    if (item === undefined) {\n      return;\n    }\n    queue.push(item + '>');\n    flood(head + 1);\n  }\n  function scan(head) {\n    if (head === 4) {\n      return;\n    }\n    const item = fixed[head];\n    if (item === undefined) {\n      return;\n    }\n    visited.push(item);\n    scan(head + 1);\n  }\n  climb(5);\n  const deep = cursor.hops;\n  cursor.node = upper;\n  cursor.hops = 0;\n  climb(5);\n  const shallow = cursor.hops;\n  flood(0);\n  scan(0);\n})();\n";

/// The TypeScript projection of the slices.
const SLICE_TS: &str = "(function () {\n  const items = [1, 2, 3];\n  const lastTwo = items.slice(-2);\n  const cap = 0;\n  const capZero = items.slice(-cap);\n  const capPast = items.slice(-5);\n  const middle = items.slice(1, 2);\n  const none = items.slice(3);\n  const noneTail = none.slice(-2);\n  const log: { lines: string[] } = { lines: ['a', 'b', 'c', 'd'] };\n  const trim = (keep: number): void => {\n    log.lines = log.lines.slice(-keep);\n  };\n  trim(2);\n  const kept = log.lines;\n})();\n";

/// The JavaScript projection of the slices.
const SLICE_JS: &str = "(function () {\n  const items = [1, 2, 3];\n  const lastTwo = items.slice(-2);\n  const cap = 0;\n  const capZero = items.slice(-cap);\n  const capPast = items.slice(-5);\n  const middle = items.slice(1, 2);\n  const none = items.slice(3);\n  const noneTail = none.slice(-2);\n  const log = { lines: ['a', 'b', 'c', 'd'] };\n  const trim = (keep) => {\n    log.lines = log.lines.slice(-keep);\n  };\n  trim(2);\n  const kept = log.lines;\n})();\n";

#[test]
fn bounded_self_recursion_prints_each_bound_before_the_call_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: each walk is a `function` declaration that tests its bound first (`depth === 0`, `head === 4`), returns at a
  // `null` node or an `undefined` element, and calls itself with the bound one step nearer; the calls stand after the
  // three definitions; the JavaScript erases only the annotations; the corpus pair is the pair compiled.
  // Justification: a recursion with its bound in its parameter, tested before the self-call, is the loop the model
  // does not have (the owner's ruling "Bounded recursion"); the oracle and the pinned TypeScript compiler check the
  // written pair independently.
  let module = bounded_recursion::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), BOUNDED_TS);
  std::assert_eq!(artifact.js(), BOUNDED_JS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_bounded_recursion", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[test]
fn slice_prints_lib_spelling_with_one_or_two_positions_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `slice` prints `items.slice(start)` with one position and `items.slice(start, end)` with two, a negated cap
  // as `-cap`, and the trimmed log as a write of the record's field; the corpus pair is the pair compiled.
  // Justification: `slice` is the non-mutating form a capped queue takes without a loop; the harness runs the edges.
  let module = array_slice::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), SLICE_TS);
  std::assert_eq!(artifact.js(), SLICE_JS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_array_slice", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}

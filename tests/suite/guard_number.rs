//! Numeric conversion and the inference of nullable arrays.
//!
//! Revision History
//! - 2026-12-03T20:41:53Z @AI(typewright-v1 G8, on the owner's ruling "Guard NaN and blank (Recommended)"): Pin number guards and array refusals.
//! - 2026-12-03T21:27:02Z @AI(typewright-v1 G7, on the owner's ruling "typewright$ prefix (Recommended)"): Reserve the helper namespace for generated bindings.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T04:07:10Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's rulings "Where T | null wanted (Recommended)" and "Yes, re-cut as a pin (Recommended)"): `an_array_refuses_only_when_every_element_is_bare_null` is `an_array_of_a_nullable_takes_a_bare_null_after_its_first_element`: `Block::null` is a `TsNull`, so the two all-null arrays it refused at run time (`AllNullArray`, gone) and the array led by a bare `null` it built no longer compile, and are pinned by `tests/ui/typed/array_of_bare_nulls.rs` and `array_led_by_a_bare_null.rs`; the test builds `[element, null]` and checks what it prints instead.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

#[test]
fn guarded_numbers_keep_zero_and_refuse_blank_or_nan() -> Result<(), Box<dyn std::error::Error>> {
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let text = b.constant("text", &b.string(" 0 "))?;
      b.guard_number(&text)?;
      let first = b.guard_number(&text)?;
      b.constant("accepted", &first)?;
      b.guard_number(&text)?;
      Ok(())
    },
  )?;
  let (ts, _) = crate::corpus_typed::emit_typed("typed_guard_number", module.module())?;
  let ts = std::fs::read_to_string(ts)?;
  std::assert!(
    ts.contains("const typewright$number1 = Number(text);"),
    "{ts}"
  );
  std::assert!(
    ts.contains("if (text.trim() === '' || Number.isNaN(typewright$number1)) {\n    return;"),
    "{ts}"
  );
  std::assert!(ts.contains("const accepted = typewright$number1;"), "{ts}");
  std::assert!(ts.contains("Number.isNaN(typewright$number2)"), "{ts}");
  Ok(())
}

#[test]
fn an_array_of_a_nullable_takes_a_bare_null_after_its_first_element()
-> Result<(), Box<dyn std::error::Error>> {
  // Test: `[element, null]`, with `element` the `Element | null` of `document.querySelector('div')`, builds, and its
  // constant prints `const found = [document.querySelector('div'), null];` in both projections, annotated
  // `(Element | null)[]` in the audit projection.
  // Justification: the first element supplies the array's type, so TypeScript infers `(Element | null)[]` and a
  // later element may be a bare `null`, which is given where an `Element | null` is wanted (the owner's ruling "Where
  // T | null wanted (Recommended)"). An array of bare nulls, or one led by a bare `null`, would infer `null[]` and
  // refuse a later typed write, so neither compiles (`tests/ui/typed/array_of_bare_nulls.rs`,
  // `array_led_by_a_bare_null.rs`, the owner's ruling "Yes, re-cut as a pin (Recommended)").
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let element = b.document().query_selector(&b.string("div"))?;
      let found = b.array(&element, &[&b.null()])?;
      b.constant("found", &found)?;
      Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  assert_eq!(
    artifact.ts(),
    "(function () {\n  const found = [document.querySelector('div'), null];\n})();\n"
  );
  assert_eq!(artifact.js(), artifact.ts());
  assert_eq!(
    artifact.audit_ts(),
    "(function () {\n  const found: (Element | null)[] = [document.querySelector('div'), null];\n})();\n"
  );
  Ok(())
}

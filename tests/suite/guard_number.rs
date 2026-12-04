//! Numeric conversion and the inference of nullable arrays.
//!
//! Revision History
//! - 2026-12-03T20:41:53Z @AI(PRD-875-EXT G8, on Scott's ruling "Guard NaN and blank (Recommended)"): Pin number guards and array refusals.
//! - 2026-12-03T21:27:02Z @AI(PRD-875-EXT G7, on Scott's ruling "typewright$ prefix (Recommended)"): Reserve the helper namespace for generated bindings.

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
  let (ts, _) = crate::corpus_typed::emit_typed("typed_guard_number", &module)?;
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
fn an_array_refuses_only_when_every_element_is_bare_null() -> Result<(), Box<dyn std::error::Error>>
{
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let null = b.null::<typewright::rust::element::Element>();
      assert_eq!(
        b.array(&null, &[]).err(),
        Some(typewright::error::build_error::BuildError::AllNullArray)
      );
      assert_eq!(
        b.array(&null, &[&null]).err(),
        Some(typewright::error::build_error::BuildError::AllNullArray)
      );
      let element = b.document().query_selector(&b.string("div"))?;
      b.array(&element, &[&null])?;
      b.array(&null, &[&element])?;
      Ok(())
    },
  )?;
  assert_eq!(
    typewright::error::build_error::BuildError::AllNullArray.to_string(),
    "an array needs at least one element other than bare null"
  );
  Ok(())
}

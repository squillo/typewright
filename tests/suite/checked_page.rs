//! Check the shape of a decoded page.
//!
//! Revision History
//! - 2026-12-03T21:33:31Z @AI(PRD-875-EXT G7, on Scott's ruling "data_record! macro (Recommended)"): Check names, field views and declarations without a network request.
//! - 2026-12-03T21:41:58Z @AI(PRD-875-EXT G7, on Scott's ruling "Decoder from data model (Recommended)"): Refuse conflicting declarations and preserve empty record shapes.

typewright::data_record! {
  #[derive(serde::Deserialize,serde::Serialize)]
  #[serde(rename_all="camelCase")]
  pub struct CheckedPage {
    pub items:Vec<String>,
    pub next_page:Option<u8>,
  }
}

#[test]
fn checked_pages_register_one_local_type_and_one_decoder_and_read_the_wire_keys()
-> Result<(), Box<dyn std::error::Error>> {
  type Data = typewright::rust::serde_trace::data::Data<CheckedPage>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let input = b.reject::<typewright::rust::unknown::Unknown, _>(&b.string("fixture"))?;
      let decoded = input.then_decode::<CheckedPage>(b)?;
      let handler = b.void_arrow1::<Data, _>("body", |b, body| {
        let view = body.fields()?;
        b.constant("items", &view.items)?;
        b.constant("next", &view.next_page)?;
        Ok(())
      })?;
      let failed = b.void_arrow(|_| Ok(()))?;
      b.run(&decoded.then(&handler)?.catch(&failed)?)?;
      let again = input.then_decode::<CheckedPage>(b)?;
      b.run(&again.then(&handler)?.catch(&failed)?)
    },
  )?;
  let art = typewright::domain::compile_native::compile_native(&module);
  assert_eq!(art.ts().matches("interface CheckedPage").count(), 1);
  assert!(art.ts().starts_with(
    "(function () {
  interface CheckedPage"
  ));
  assert_eq!(art.js().matches("interface CheckedPage").count(), 0);
  assert_eq!(
    art
      .js()
      .matches("const typewright$decode$CheckedPage")
      .count(),
    1
  );
  assert_eq!(
    art
      .js()
      .matches(".then(typewright$decode$CheckedPage)")
      .count(),
    2
  );
  assert!(art.js().contains("const items = body.items;"));
  assert!(art.js().contains("const next = body.nextPage;"));
  crate::corpus_typed::emit_typed("typed_checked_page", &module)?;
  Ok(())
}

#[test]
fn an_annotation_alone_introduces_its_local_type_without_a_decoder()
-> Result<(), Box<dyn std::error::Error>> {
  type Data = typewright::rust::serde_trace::data::Data<CheckedPage>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let handler = b.void_arrow1::<Data, _>("body", |_, _| Ok(()))?;
      b.constant("handler", &handler)?;
      Ok(())
    },
  )?;
  let art = typewright::domain::compile_native::compile_native(&module);
  assert!(art.ts().contains("interface CheckedPage"));
  assert!(art.ts().contains("body: CheckedPage"));
  assert!(!art.ts().contains("typewright$decode$"));
  for name in [
    "typewright$other",
    "typewright$decode$CheckedPage",
    "typewright$elements",
  ] {
    assert!(typewright::domain::js_literal::js_ident::JsIdent::new(name).is_err());
    assert!(typewright::domain::js_literal::unicode_ident::UnicodeIdent::new(name).is_err());
  }
  crate::corpus_typed::emit_typed("typed_local_page", &module)?;
  Ok(())
}

typewright::data_record! {
  #[derive(serde::Deserialize)]
  pub struct EmptyPage {}
}

#[test]
fn an_empty_record_has_an_empty_view() -> Result<(), Box<dyn std::error::Error>> {
  type Data = typewright::rust::serde_trace::data::Data<EmptyPage>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let arrow = b.void_arrow1::<Data, _>("empty", |_, empty| {
        let () = empty.fields()?;
        Ok(())
      })?;
      b.constant("inspect", &arrow)?;
      Ok(())
    },
  )?;
  assert!(
    typewright::domain::compile_native::compile_native(&module)
      .ts()
      .contains("interface EmptyPage {}")
  );
  Ok(())
}

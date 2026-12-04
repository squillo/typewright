//! Check the promise boundary of a network body.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(PRD-875-EXT G7, on Scott's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-03T23:23:59Z @AI(PRD-875-EXT 06, on Scott's ruling "Approve, retire old later (Recommended)"): Check the response body through the Block helper.

#[test]
fn a_json_body_remains_unknown_after_handler_adoption() -> Result<(), Box<dyn std::error::Error>> {
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let fetched = b.fetch(&b.string("/pages"))?;
      let check = b.arrow1::<typewright::rust::dom::net::response::Response,typewright::rust::promise::Promise<typewright::rust::unknown::Unknown>,_>("response", |b, response| {
      let ok = typewright::rust::dom::net::response::ResponseMembers::ok(&**response)?;
      let status = typewright::rust::dom::net::response::ResponseMembers::status(&**response)?;
      Ok(ok.choose(&b.response_json(response)?, &b.reject(&status)?))
    })?;
      let body = fetched.then_value(&check)?;
      let _body = b.constant("body", &body)?;
      Ok(())
    },
  )?;
  let printed = typewright::domain::compile_native::compile_native(&module);
  assert!(printed.ts().contains("fetch('/pages').then("));
  assert!(
    printed
      .ts()
      .contains("response.ok ? response.json() : Promise.reject(response.status)")
  );
  crate::corpus_typed::emit_typed("typed_json_body", &module)?;
  Ok(())
}

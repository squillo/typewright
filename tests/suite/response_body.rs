//! Check the promise boundary of a network body.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-03T23:23:59Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Check the response body through the Block helper.
//! - 2026-12-04T00:25:51Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Check the unknown Request body through the Block helper.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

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
  let printed = typewright::domain::compile_native::compile_native(module.module());
  assert!(printed.ts().contains("fetch('/pages').then("));
  assert!(
    printed
      .ts()
      .contains("response.ok ? response.json() : Promise.reject(response.status)")
  );
  crate::corpus_typed::emit_typed("typed_json_body", module.module())?;
  Ok(())
}

#[test]
fn a_request_body_also_parses_to_unknown() -> Result<(), Box<dyn std::error::Error>> {
  type Json = typewright::rust::promise::Promise<typewright::rust::unknown::Unknown>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let read = b.arrow1::<typewright::rust::dom::net::request::Request, Json, _>(
        "request",
        |b, request| b.response_json(request),
      )?;
      b.constant("readBody", &read)?;
      Ok(())
    },
  )?;
  let art = typewright::domain::compile_native::compile_native(module.module());
  assert!(
    art
      .ts()
      .contains("(request: Request): Promise< unknown> => request.json()")
  );
  crate::corpus_typed::emit_typed("typed_request_body", module.module())?;
  Ok(())
}

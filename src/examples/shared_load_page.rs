//! `shared_load_page`: the statements of the shared-page program, whose TypeScript types ts-rs declares and whose wire
//! typewright proves, written once for both of its forms.
//!
//! A click on `more` shows `Loading` in `note`, asks `/v1/shared`, rejects a non-ok status, and decodes the body with
//! the decoder built from `SharedPage`'s serde trace (`then_decode_shared`, given the example's bindings at the call);
//! each item's name is appended to `results` and `note` shows the total count. Any failure (a refused request, a
//! non-ok status, a body that is not JSON or not a `SharedPage`) writes `Refused`.
//!
//! The bindings are `./bindings`, exported under `ts_rs::Config::new().with_large_int("number")`. Where the shared
//! types are declared is the script's business, not these statements': `shared_load` builds them into an ES module
//! that imports each type at its top level (`import type { SharedPage } from './bindings/SharedPage';`), and
//! `shared_load_classic` into a classic IIFE that aliases each one at the top of its body
//! (`type SharedPage = import('./bindings/SharedPage').SharedPage;`).
//!
//! Revision History
//! - 2026-12-22T03:48:16Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): NEW. `shared_load`'s statements, moved here unchanged but for the bindings, which `then_decode_shared` now takes at the call, so `shared_load_classic` prints the same page as a classic script.

/// The shared-page program's statements, at the top of a page script.
pub fn shared_load_page(
  b: &mut crate::rust::block::Block<
    '_,
    '_,
    crate::rust::ts_void::TsVoid,
    crate::rust::in_page::InPage,
  >,
) -> std::result::Result<(), crate::error::build_error::BuildError> {
  type List = crate::rust::dom::html::htmlu_list_element::HtmluListElement;
  type Paragraph = crate::rust::dom::html::html_paragraph_element::HtmlParagraphElement;
  type Response = crate::rust::dom::net::response::Response;
  type Body = crate::rust::promise::Promise<crate::rust::unknown::Unknown>;
  type Page = crate::examples::shared_page::SharedPage;
  type CheckedPage = crate::rust::serde_trace::data::Data<Page>;
  let shared = crate::rust::serde_trace::ts_rs_bindings::TsRsBindings::new(
    "./bindings",
    ts_rs::Config::new().with_large_int("number"),
  )?;
  let doc = b.document();
  let more = b.constant("more", &doc.get_element_by_id(&b.string("more"))?)?;
  let more = b.guard_not_null(&more)?;
  let list = b.constant("list", &doc.get_element_by_id(&b.string("results"))?)?;
  let list = b.guard_instance_of::<_, List>(&list)?;
  let note = b.constant("note", &doc.get_element_by_id(&b.string("note"))?)?;
  let note = b.guard_instance_of::<_, Paragraph>(&note)?;
  b.listen(&*more, crate::rust::click::Click, "event", false, |b, _| {
    note.set_text_content(b, &b.string("Loading"))?;
    let sent = b.fetch(&b.string("/v1/shared"))?;
    let check = b.arrow1::<Response, Body, _>("response", |b, response| {
      let ok = crate::rust::dom::net::response::ResponseMembers::ok(&**response)?;
      let status = crate::rust::dom::net::response::ResponseMembers::status(&**response)?;
      Ok(ok.choose(&b.response_json(response)?, &b.reject(&status)?))
    })?;
    let checked = sent
      .then_value(&check)?
      .then_decode_shared::<Page>(b, &shared)?;
    let render = b.void_arrow1::<CheckedPage, _>("body", |b, body| {
      let page = body.fields()?;
      b.walk(&page.items, "item", |w, item| {
        w.append_list_item(&list, "entry", &item.fields()?.name)?;
        Ok(w.again())
      })?;
      let total = b.string_of(&page.total_count)?;
      note.set_text_content(b, &total)
    })?;
    let failed = b.void_arrow(|b| note.set_text_content(b, &b.string("Refused")))?;
    b.run(&checked.then(&render)?.catch(&failed)?)
  })
}

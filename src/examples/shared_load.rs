//! `shared_load`: a page that loads a list whose TypeScript types ts-rs declares and whose wire typewright proves.
//!
//! The problem: a Rust service and a TypeScript page share the type of a response. ts-rs owns the shared
//! declaration (`bindings/SharedPage.ts`, `bindings/SharedItem.ts`); the page must not declare it again, and must
//! still refuse a body of the wrong shape at run time. A click on `more` shows `Loading` in `note`, asks
//! `/v1/shared`, rejects a non-ok status, and decodes the body with the decoder built from `SharedPage`'s serde
//! trace (`then_decode_shared`); each item's name is appended to `results` and `note` shows the total count. Any
//! failure (a refused request, a non-ok status, a body that is not JSON or not a `SharedPage`) writes `Refused`.
//!
//! The printed program is an ES module: `import type { SharedItem } from './bindings/SharedItem';` and
//! `import type { SharedPage } from './bindings/SharedPage';`, then the house IIFE with the decoders and no
//! `interface` of its own. It is built only because ts-rs's declarations of both types agree with their serde
//! traces (`TsRsAgreement`), under `ts_rs::Config::new().with_large_int("number")`.
//!
//! Layer and what covers it: the typed layer (`rust`). Its TypeScript is pinned byte for byte, with its
//! JavaScript, in `tests/suite/ts_rs_bindings.rs`, which also writes its labelled corpus pair; its behaviour vectors,
//! a good payload and three of the wrong shape, are in `harness/tests/suite/ts_rs_bindings.rs`.
//!
//! Revision History
//! - 2026-12-09T03:31:17Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

/// The shared-page program, importing its declarations from `./bindings`.
pub fn shared_load() -> crate::examples::l0::Built {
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
  Ok(crate::rust::script::Script::module_iife(
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    shared,
    |b| {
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
        let checked = sent.then_value(&check)?.then_decode_shared::<Page>(b)?;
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
    },
  )?)
}

//! `load_more`: a results list that loads its next page on demand and shows a visible failure.
//!
//! The problem: a list grows one page at a time when the visitor presses a button. When the request
//! fails, the visitor must SEE that it failed, and pressing the button again must ask for the same page,
//! not skip one. The program keeps the number of the last page it rendered in the attribute `data-page` of
//! the element `more` (it starts at 1). A click asks for page = current + 1, with the URL `/v1/items?page=`
//! followed by the page, shows `Loading` in the element `note`, and parses the answer. A response that is
//! not `ok` becomes a rejection (`Promise.reject(response.status)`), and the body is decoded as an
//! `ItemsPage` before the first item is read, so one `.catch` covers a refused request, a non-ok status, a
//! body that is not JSON and a body of the wrong shape: it writes `Could not load more` to `note`. Only
//! after a successful render does the program advance `data-page` and clear `note`, which is why a retry
//! after a failure asks for the same page.
//!
//! A page for this program provides three elements, `more` (a button carrying `data-page`), `results` (a
//! `ul` the program appends `li` items to) and `note` (a `p`), and the globals `fetch`, `Promise`, `Number`
//! and `String`. The answer to page N is a JSON object with an `items` array of strings. The program
//! publishes nothing: it reports through the elements, the attribute and the requests it makes.
//!
//! Layer and what covers it: the program is built only through the typed layer (`rust`). Its printed
//! TypeScript is pinned byte for byte, with the JavaScript as that pin minus its annotation spellings, in
//! `tests/suite/examples_tour.rs`, which also writes its labelled corpus pair for the independent oracle;
//! its behaviour vectors, against scripted `fetch` answers, are in `harness/tests/suite/examples_tour.rs`.
//! No real-browser run stands behind it. The untyped L0 original that this program replaced is retired.
//! GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:25:39Z @AI(typewright-v1 D0): NEW.
//! - 2026-11-05T14:35:49Z @AI(typewright-v1 D0): de-duplication. The element lookup is the kit's `by_id`
//!   and the result alias is the kit's `Made<T>`; the printed program is unchanged.
//! - 2026-11-06T01:06:03Z @AI(typewright-v1 D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T21:24:35Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-03T23:16:00Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Take the checked list as a Block helper argument.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the untyped L0 original and its private helpers are retired; the typed program is the example, and the module documentation says so.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Fetch a checked page and append each item as text.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
pub fn typed_load_more()
-> std::result::Result<crate::rust::program::Program, crate::examples::l0::Failure> {
  type List = crate::rust::dom::html::htmlu_list_element::HtmluListElement;
  type Paragraph = crate::rust::dom::html::html_paragraph_element::HtmlParagraphElement;
  type Response = crate::rust::dom::net::response::Response;
  type Body = crate::rust::promise::Promise<crate::rust::unknown::Unknown>;
  type Page = crate::examples::items_page::ItemsPage;
  type CheckedPage = crate::rust::serde_trace::data::Data<Page>;
  Ok(crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let doc = b.document();
      let more = b.constant("more", &doc.get_element_by_id(&b.string("more"))?)?;
      let more = b.guard_not_null(&more)?;
      let list = b.constant("list", &doc.get_element_by_id(&b.string("results"))?)?;
      let list = b.guard_instance_of::<_, List>(&list)?;
      let note = b.constant("note", &doc.get_element_by_id(&b.string("note"))?)?;
      let note = b.guard_instance_of::<_, Paragraph>(&note)?;
      b.listen(&*more, crate::rust::click::Click, "event", false, |b, _| {
        let raw = b.constant("current", &more.get_attribute(&b.string("data-page"))?)?;
        let raw = b.guard_not_null(&raw)?;
        let current = b.guard_number(&raw)?;
        let page = b.string_of(&current.plus_number(&b.number(1.0)))?;
        let page = b.constant("page", &page)?;
        note.set_text_content(b, &b.string("Loading"))?;
        let sent = b.fetch(&b.string("/v1/items?page=").concat(&page))?;
        let check = b.arrow1::<Response, Body, _>("response", |b, response| {
          let ok = crate::rust::dom::net::response::ResponseMembers::ok(&**response)?;
          let status = crate::rust::dom::net::response::ResponseMembers::status(&**response)?;
          Ok(ok.choose(&b.response_json(response)?, &b.reject(&status)?))
        })?;
        let checked = sent.then_value(&check)?.then_decode::<Page>(b)?;
        let render = b.void_arrow1::<CheckedPage, _>("body", |b, body| {
          b.walk(&body.fields()?.items, "item", |w, item| {
            w.append_list_item(&list, "entry", item)?;
            Ok(w.again())
          })?;
          b.set_data_attribute(
            &more,
            crate::rust::html_attribute::DataAttribute::Page,
            &page,
          )?;
          note.set_text_content(b, &b.string(""))
        })?;
        let failed =
          b.void_arrow(|b| note.set_text_content(b, &b.string("Could not load more")))?;
        b.run(&checked.then(&render)?.catch(&failed)?)
      })
    },
  )?)
}

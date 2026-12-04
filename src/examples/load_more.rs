//! `load_more`: a results list that loads its next page on demand and shows a visible failure.
//!
//! The problem: a list grows one page at a time when the visitor presses a button. When the request
//! fails, the visitor must SEE that it failed, and pressing the button again must ask for the same page,
//! not skip one. The program keeps the number of the last page it rendered in the attribute `data-page` of
//! the element `more` (it starts at 1). A click asks for page = current + 1, with the URL `/v1/items?page=`
//! followed by the page, shows `Loading` in the element `note`, and parses the answer. A response that is
//! not `ok` becomes a rejection (`Promise.reject(response.status)`, chosen with a conditional), so one
//! `.catch` covers a refused request, a non-ok status and a body that cannot be rendered: it writes
//! `Could not load more` to `note`. Only after a successful render does the program advance `data-page`
//! and clear `note`, which is why a retry after a failure asks for the same page.
//!
//! A page for this program provides three elements, `more` (a button carrying `data-page`), `results` (a
//! list the program appends `li` items to) and `note` (a text element), and the globals `fetch`,
//! `Promise`, `Number` and `String`. The answer to page N is a JSON object with an `items` array of
//! strings. The program publishes nothing: it reports through the elements, the attribute and the
//! requests it makes.
//!
//! Layer and what covers it: this is an L0 program, built from the body model (`domain::ts_module`) through
//! the shared kit `examples::l0`, not from the typed layer. The typed layer's guarantees (well typed by
//! construction, zero `tsc` diagnostics) do NOT cover it. What covers it is the printer's own
//! well-formedness (an independent parser reads the printed text back, and erasing the types from the
//! TypeScript gives the JavaScript) and the behaviour vectors, which run it in an embedded engine against
//! scripted `fetch` answers. No `tsc` run and no real-browser run stands behind it.
//!
//! Its printed bytes are pinned in `tests/suite/examples_tour.rs`; its behaviour vectors are in
//! `harness/tests/suite/examples_tour.rs`. GENERIC ONLY (SQUILLO_BOOK ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:25:39Z @AI(PRD-875-EXT D0): NEW.
//! - 2026-11-05T14:35:49Z @AI(PRD-875-EXT D0): de-duplication. The element lookup is the kit's `by_id`
//!   and the result alias is the kit's `Made<T>`; the printed program is unchanged.
//! - 2026-11-06T01:06:03Z @AI(PRD-875-EXT D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T21:24:35Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-03T23:16:00Z @AI(PRD-875-EXT 06, on Scott's ruling "Approve, retire old later (Recommended)"): Take the checked list as a Block helper argument.

/// A node of the body model that reads as an expression.
type Expr = crate::domain::ts_module::expr::Expr;

/// A statement of the body model.
type Stmt = crate::domain::ts_module::stmt::Stmt;

/// A type annotation of the body model.
type Ty = crate::domain::ts_module::types::TsType;

/// The first `then` callback: parse the body of an `ok` response, and turn any other response into a
/// rejection carrying its status, so the one `catch` at the end of the chain sees it.
fn checked() -> crate::examples::l0::Made<Expr> {
  let response = || crate::examples::l0::id("response");
  let outcome = Expr::conditional(
    crate::examples::l0::dot(response()?, "ok")?,
    crate::examples::l0::call(response()?, "json", std::vec![])?,
    crate::examples::l0::call(
      crate::examples::l0::id("Promise")?,
      "reject",
      std::vec![crate::examples::l0::dot(response()?, "status")?],
    )?,
  );
  crate::examples::l0::arrow(
    std::vec![(
      "response",
      std::option::Option::Some(Ty::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Response,
      )),
    )],
    std::option::Option::None,
    std::vec![Stmt::Return(std::option::Option::Some(outcome))],
  )
}

/// The callback for one item: append `<li>item</li>` to the list.
fn each_item() -> crate::examples::l0::Made<Expr> {
  let created = crate::examples::l0::call(
    crate::examples::l0::id("document")?,
    "createElement",
    std::vec![Expr::string("li")],
  )?;
  let append = crate::examples::l0::call(
    crate::examples::l0::id("list")?,
    "appendChild",
    std::vec![crate::examples::l0::id("entry")?],
  )?;
  crate::examples::l0::arrow(
    std::vec![("item", std::option::Option::Some(Ty::String))],
    std::option::Option::Some(Ty::Void),
    std::vec![
      crate::examples::l0::bind("entry", std::option::Option::None, created)?,
      crate::examples::l0::set(
        crate::examples::l0::id("entry")?,
        "textContent",
        crate::examples::l0::id("item")?,
      )?,
      crate::examples::l0::run(append),
    ],
  )
}

/// The second `then` callback: append every item, and only then advance `data-page` and clear the note.
fn render() -> crate::examples::l0::Made<Expr> {
  let each = crate::examples::l0::call(
    crate::examples::l0::dot(crate::examples::l0::id("body")?, "items")?,
    "forEach",
    std::vec![each_item()?],
  )?;
  let advance = crate::examples::l0::call(
    crate::examples::l0::id("more")?,
    "setAttribute",
    std::vec![Expr::string("data-page"), crate::examples::l0::id("page")?],
  )?;
  crate::examples::l0::arrow(
    std::vec![("body", std::option::Option::None)],
    std::option::Option::None,
    std::vec![
      crate::examples::l0::run(each),
      crate::examples::l0::run(advance),
      crate::examples::l0::set(
        crate::examples::l0::id("note")?,
        "textContent",
        Expr::string(""),
      )?,
    ],
  )
}

/// The `catch` callback: make the failure visible.
fn failed() -> crate::examples::l0::Made<Expr> {
  crate::examples::l0::arrow(
    std::vec![],
    std::option::Option::Some(Ty::Void),
    std::vec![crate::examples::l0::set(
      crate::examples::l0::id("note")?,
      "textContent",
      Expr::string("Could not load more"),
    )?],
  )
}

/// The request chain: `fetch(url).then(checked).then(render).catch(failed)`, for the page held in the
/// local `page`.
fn chain() -> crate::examples::l0::Made<Expr> {
  let url = crate::examples::l0::plus(
    Expr::string("/v1/items?page="),
    crate::examples::l0::id("page")?,
  );
  let sent =
    crate::examples::l0::apply(crate::domain::ts_module::host_member::FETCH, std::vec![url])?;
  let parsed = crate::examples::l0::call(sent, "then", std::vec![checked()?])?;
  let shown = crate::examples::l0::call(parsed, "then", std::vec![render()?])?;
  crate::examples::l0::call(shown, "catch", std::vec![failed()?])
}

/// The click listener: work out the next page, show `Loading`, and start the request chain.
fn clicked() -> crate::examples::l0::Made<Expr> {
  let current = crate::examples::l0::call(
    crate::examples::l0::id("more")?,
    "getAttribute",
    std::vec![Expr::string("data-page")],
  )?;
  let number = crate::examples::l0::apply("Number", std::vec![current])?;
  let next = crate::examples::l0::apply(
    "String",
    std::vec![crate::examples::l0::plus(number, Expr::number(1.0))],
  )?;
  crate::examples::l0::on_click(std::vec![
    crate::examples::l0::bind("page", std::option::Option::None, next)?,
    crate::examples::l0::set(
      crate::examples::l0::id("note")?,
      "textContent",
      Expr::string("Loading"),
    )?,
    crate::examples::l0::run(chain()?),
  ])
}

/// A results list loads the next page on demand; when the request fails the visitor sees it, and
/// pressing the button again asks for the SAME page, not the one after.
///
/// The page needs the elements `more` (carrying `data-page`, which starts at 1), `results` and `note`.
/// A click asks for `/v1/items?page=` followed by the current page plus one, shows `Loading`, renders
/// each string of the answer's `items` array as a list item, and only then advances `data-page`. A
/// failure of any kind, including a response that is not `ok` (turned into a rejection with the
/// response status), ends in the one `catch`, which shows `Could not load more` and leaves `data-page`
/// alone.
///
/// This is an L0 program (see the module documentation for what covers it); the doctest asserts
/// structure only, and the byte table lives in `tests/suite/examples_tour.rs`.
///
/// ```
/// let module = typewright::examples::load_more::load_more()?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// let (ts, js) = (artifact.ts(), artifact.js());
/// // The TypeScript carries annotations the JavaScript does not.
/// std::assert_ne!(ts, js);
/// // The JavaScript is the TypeScript with exactly those annotation spellings removed.
/// let erased = ts
///   .replace(": MouseEvent", "")
///   .replace(": Response", "")
///   .replace(": string", "")
///   .replace(": void", "");
/// std::assert_eq!(js, erased.as_str());
/// // What makes this the load-more program: its URL prefix and its rejection of a non-ok response.
/// std::assert!(js.contains("'/v1/items?page=' + page"));
/// std::assert!(js.contains("response.ok ? response.json() : Promise.reject(response.status)"));
/// // Building it again gives the same value.
/// std::assert_eq!(module, typewright::examples::load_more::load_more()?);
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
pub fn load_more() -> crate::examples::l0::Built {
  let listener = crate::examples::l0::listen::<crate::examples::l0::Click>(
    crate::examples::l0::id("more")?,
    clicked()?,
    false,
  )?;
  std::result::Result::Ok(crate::examples::l0::page(std::vec![
    crate::examples::l0::by_id("more", "more")?,
    crate::examples::l0::by_id("list", "results")?,
    crate::examples::l0::by_id("note", "note")?,
    listener,
  ]))
}

/// Fetch a checked page and append each item as text.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
pub fn typed_load_more() -> crate::examples::l0::Built {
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

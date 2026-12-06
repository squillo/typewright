//! The closed theme read, RUN: `typewright::examples::theme_hook`'s generated hook through the one Boa harness.
//!
//! The hook is the module `hooks_server()` prints, declared as the stub `./hooks.server.js`; `@sveltejs/kit/hooks`
//! is a generated stub whose `sequence` returns its one handler. The script under test is a generated consumer that
//! imports `handle`, calls it with a request double and publishes the page it resolves to. The double answers
//! `event.url.searchParams.get('theme')` with the query value (`null` when there is none),
//! `event.cookies.get('colortheme')` with the cookie value (`undefined` when there is none), and `resolve(event,
//! options)` with a fixed page passed through `options.transformPageChunk({ html, done })` when the hook gives
//! options. Nothing here is hand-written JavaScript: every module is printed from the model.
//!
//! Asked by the a consumer lane for the keeper's cell (OS 257445), on the owner's ruling Q145, so that no Boa context is
//! built outside this harness (the design book §526).
//!
//! Revision History
//! - 2026-11-20T01:15:46Z @AI(typewright-v1, the closed theme read, on the owner's ruling Q145 "TypeWright prints fix now"): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Failure = crate::common::Failure;

type Expr = crate::common::Expr;

/// The specifier the consumer imports the hook from.
const HOOK: &str = "./hooks.server.js";

/// The specifier the hook imports `sequence` from.
const KIT_HOOKS: &str = "@sveltejs/kit/hooks";

/// The page the resolve double renders, before any transform.
const PAGE: &str = "<html data-theme=\"\"><body></body></html>";

/// A generated module as a script source.
fn source(
  module: &typewright::domain::ts_module::module::TsModule,
) -> typewright::domain::vectors::script_source::ScriptSource {
  typewright::domain::vectors::script_source::ScriptSource::Generated(
    typewright::domain::compile_native::compile_native(module),
  )
}

/// A module of `items`, in the `SingleQuote` style.
fn module_of(
  items: std::vec::Vec<typewright::domain::ts_module::module_item::ModuleItem>,
) -> typewright::domain::ts_module::module::TsModule {
  typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    items,
  )
}

/// `(params) => { body }`.
fn arrow(
  params: &[&str],
  body: std::vec::Vec<crate::common::Stmt>,
) -> std::result::Result<Expr, Failure> {
  let mut bindings = std::vec::Vec::new();
  for param in params {
    bindings.push(typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident(param)?,
    ));
  }
  std::result::Result::Ok(Expr::arrow(bindings, std::option::Option::None, body))
}

/// `return value;`.
fn returns(value: Expr) -> crate::common::Stmt {
  crate::common::Stmt::Return(std::option::Option::Some(value))
}

/// `(key) => { return key === 'wanted' ? value : missing; }`: a `get` that answers `wanted` alone.
fn getter(wanted: &str, value: Expr, missing: Expr) -> std::result::Result<Expr, Failure> {
  arrow(
    &["key"],
    std::vec![returns(Expr::conditional(
      crate::common::same(crate::common::name("key")?, crate::common::text(wanted)),
      value,
      missing,
    ))],
  )
}

/// `export const sequence = (handler) => { return handler; };`: SvelteKit's `sequence` for one handler.
fn kit_hooks() -> std::result::Result<typewright::domain::ts_module::module::TsModule, Failure> {
  std::result::Result::Ok(module_of(std::vec![
    typewright::domain::ts_module::module_item::ModuleItem::ExportConst {
      binding: typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident(
        "sequence"
      )?),
      init: arrow(
        &["handler"],
        std::vec![returns(crate::common::name("handler")?)]
      )?,
    },
  ]))
}

/// The consumer: `import { handle } from './hooks.server.js';`, then `handle(request).then((page) => {
/// globalThis.page = page; });`, the request double holding `query` and `cookie`.
fn consumer(
  query: std::option::Option<&str>,
  cookie: std::option::Option<&str>,
) -> std::result::Result<typewright::domain::ts_module::module::TsModule, Failure> {
  let query = query.map_or_else(Expr::null, Expr::string);
  let cookie = cookie.map_or_else(Expr::undefined, Expr::string);
  let search_params = Expr::object(std::vec![("get", getter("theme", query, Expr::null())?)])?;
  let cookies = Expr::object(std::vec![(
    "get",
    getter("colortheme", cookie, Expr::undefined())?
  )])?;
  let event = Expr::object(std::vec![
    (
      "url",
      Expr::object(std::vec![("searchParams", search_params)])?
    ),
    ("cookies", cookies),
  ])?;
  let chunk = Expr::object(std::vec![
    ("html", crate::common::text(PAGE)),
    ("done", Expr::boolean(true)),
  ])?;
  let resolve = arrow(
    &["event", "options"],
    std::vec![returns(Expr::conditional(
      crate::common::same(crate::common::name("options")?, Expr::undefined()),
      crate::common::text(PAGE),
      crate::common::call(
        crate::common::name("options")?,
        "transformPageChunk",
        std::vec![chunk]
      )?,
    ))],
  )?;
  let request = Expr::object(std::vec![("event", event), ("resolve", resolve)])?;
  let publish = arrow(
    &["page"],
    std::vec![crate::common::run(Expr::assign(
      typewright::domain::ts_module::reference::Reference::member(
        crate::common::name("globalThis")?,
        typewright::domain::ts_module::member_name::MemberName::new("page")?,
      ),
      crate::common::name("page")?,
    ))],
  )?;
  let handled = Expr::call(crate::common::name("handle")?, std::vec![request]);
  std::result::Result::Ok(module_of(std::vec![
    typewright::domain::ts_module::module_item::ModuleItem::Import {
      specifier: std::string::String::from(HOOK),
      clause: typewright::domain::ts_module::import_clause::ImportClause::Named(std::vec![
        typewright::domain::ts_module::import_name::ImportName::new(
          crate::common::ident("handle")?,
          crate::common::ident("handle")?,
        ),
      ]),
    },
    typewright::domain::ts_module::module_item::ModuleItem::Run(std::vec![crate::common::run(
      crate::common::call(handled, "then", std::vec![publish])?
    )]),
  ]))
}

/// The page the hook resolves to for a request holding `query` and `cookie`.
fn page_for(
  query: std::option::Option<&str>,
  cookie: std::option::Option<&str>,
) -> std::result::Result<serde_json::Value, Failure> {
  let mut session = crate::common::session(std::vec![], std::vec![], &["page"])?;
  session.artifact = source(&consumer(query, cookie)?);
  session.stub_modules = std::vec![
    typewright::domain::vectors::stub_module::StubModule {
      specifier: std::string::String::from(HOOK),
      source: source(&typewright::examples::theme_hook::hooks_server()?),
    },
    typewright::domain::vectors::stub_module::StubModule {
      specifier: std::string::String::from(KIT_HOOKS),
      source: source(&kit_hooks()?),
    },
  ];
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(outcome.requested_specifiers, std::vec![HOOK, KIT_HOOKS]);
  std::assert!(outcome.refusals.is_empty(), "{:?}", outcome.refusals);
  match &outcome.values[0].value {
    typewright::domain::vectors::read_value::ReadValue::Json(value) => {
      std::result::Result::Ok(value.clone())
    }
    typewright::domain::vectors::read_value::ReadValue::Undefined => std::result::Result::Err(
      Failure::from("`page` read as undefined: the hook's promise never published"),
    ),
  }
}

#[test]
fn a_hostile_or_unknown_theme_leaves_the_attribute_untouched_from_either_source()
-> std::result::Result<(), Failure> {
  // Test: run in Boa, the generated hook resolves the page unchanged for a query theme holding a double quote, a
  // cookie theme holding one, `DARK`, `dark ` (the decoded `dark%20`), and an unknown query theme beside a valid
  // cookie (the query is chosen first, so the cookie does not apply).
  // Justification: the closed read (the owner's ruling Q145; the a consumer runtime chapter §9.2 and §9.4, "hostile and
  // unknown values declined from BOTH sources"): the shipped hook wrote any value into `data-theme="…"`, so a quote
  // in a crafted link or cookie broke out of the attribute. These are the keeper's four refusals (OS 257445) and the
  // precedence the keeper kept: a crafted link cannot steer which source is read.
  let quoted = "dark\" onmouseover=\"alert(1)";
  let cases = [
    (std::option::Option::Some(quoted), std::option::Option::None),
    (std::option::Option::None, std::option::Option::Some(quoted)),
    (std::option::Option::Some("DARK"), std::option::Option::None),
    (
      std::option::Option::Some("dark "),
      std::option::Option::None,
    ),
    (
      std::option::Option::Some("evil"),
      std::option::Option::Some("dark"),
    ),
  ];
  for (query, cookie) in cases {
    std::assert_eq!(
      page_for(query, cookie)?,
      serde_json::json!(PAGE),
      "query {query:?}, cookie {cookie:?}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn each_of_the_three_themes_is_applied_from_the_query_or_the_cookie()
-> std::result::Result<(), Failure> {
  // Test: run in Boa, the generated hook writes `dark` and `system` from the query and `light` from the cookie
  // into `data-theme`, and nothing else changes in the page.
  // Justification: the closed read must still apply what it admits, each of the three values and the cookie when
  // the query is absent; a hook that refused everything would pass the refusals above and break every theme.
  let cases = [
    (
      std::option::Option::Some("dark"),
      std::option::Option::None,
      "dark",
    ),
    (
      std::option::Option::Some("system"),
      std::option::Option::None,
      "system",
    ),
    (
      std::option::Option::None,
      std::option::Option::Some("light"),
      "light",
    ),
  ];
  for (query, cookie, theme) in cases {
    std::assert_eq!(
      page_for(query, cookie)?,
      serde_json::json!(PAGE.replace("data-theme=\"\"", &std::format!("data-theme=\"{theme}\""))),
      "query {query:?}, cookie {cookie:?}"
    );
  }
  std::result::Result::Ok(())
}

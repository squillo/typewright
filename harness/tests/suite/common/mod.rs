//! Shared test support: build a session from model statements, so no script is hand-written JavaScript.
//!
//! Every script a test runs is a `TsModule` printed by the generator (`compile_native`), never a string
//! literal, because the Rust-only rule forbids new hand JavaScript and `ScriptSource::Legacy` is counted
//! debt, not a place for new scripts.
//!
//! Revision History
//! - 2026-10-23T15:05:33Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T15:20:00Z @AI(PRD-875-EXT P1): the event-test helpers (`log_label`, `listen`, `node`, `attach`,
//!   `listener_of`, `dispatch`) moved here from `dom_events.rs`, bodies unchanged, so the window tests share
//!   them and no second copy exists.
//! - 2026-10-24T23:10:00Z @AI(PRD-875-EXT P1): now a module of the one `suite` test binary (`tests/suite/main.rs`); the helpers are unchanged.
//! - 2026-10-24T22:20:00Z @AI(PRD-875-EXT P1): `element`, `nest`, `on_page`, `ask`, `keep`, `is`, `read`, `all_true` (from `dom_selectors`), `put` and `refusal` (from `dom_attributes` and `dom_selectors`, which each had a copy) live here, bodies unchanged.
//! - 2026-10-24T20:45:00Z @AI(PRD-875-EXT P1): `caught` moved here from `dom_attributes.rs` (the selector tests share it), body unchanged.
//! - 2026-11-05T14:33:00Z @AI(PRD-875-EXT D0): the submodules `example_pages` (the eight examples' test pages) and `round_trip` (the shared `vector`, `accept`, `printed`) are declared; no existing helper changed.
//! - 2026-11-05T15:06:07Z @AI(PRD-875-EXT D0): R-e. `name`, `dot`, `call`, `bind`, `run`, `same` and `put` delegate to the one kit `typewright::examples::l0` (`id`, `dot`, `call`, `bind` with no annotation, `run`, `eq`, `set`), so no second copy of those builders exists. Signatures and behaviour unchanged; no test body or expected value changed.
//! - 2026-11-08T22:38:41Z @AI(PRD-875-EXT A2, lane C): `set_global` now publishes through the host's `publish` capability (`publish('x', value);`, name checked at build time) instead of assigning `globalThis.x`; signature unchanged. NEW `publish_call`. The docs of `set_global`, `log_label`, `node`, `element`, `keep` and `is` say so.
//! - 2026-11-09T01:52:51Z @AI(PRD-875-EXT A2 verify M2, applied by the orchestrator): the `publish_call` doc no longer says the oracle's emitted-tree scan already shares the spelling (step E, an owned deferral, is not built).

// This module is compiled separately into every test target, and each target uses only some of the helpers:
// an unused one is expected here, so this is the one place `dead_code` is allowed.
#![allow(dead_code)]
pub mod example_pages;
pub mod round_trip;

/// Any test failure: a model refusal, a harness refusal, or an assertion helper's message.
pub type Failure = std::boxed::Box<dyn std::error::Error>;

/// A validated identifier.
pub fn ident(
  name: &str,
) -> std::result::Result<typewright::domain::js_literal::js_ident::JsIdent, Failure> {
  std::result::Result::Ok(typewright::domain::js_literal::js_ident::JsIdent::new(
    name,
  )?)
}

/// The expression for the name `name`.
pub fn name(name: &str) -> std::result::Result<typewright::domain::ts_module::expr::Expr, Failure> {
  typewright::examples::l0::id(name)
}

/// `publish('property', value);` as a statement: the host's `publish` capability sets the global `property`
/// to `value`. The name is checked here, at build time, by the rule the host applies when it runs, so a
/// name the host would refuse fails the test that builds it and not the run.
pub fn set_global(
  property: &str,
  value: typewright::domain::ts_module::expr::Expr,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, Failure> {
  let _ = ident(property)?;
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Expression(
    publish_call(std::vec![
      typewright::domain::ts_module::expr::Expr::string(property),
      value,
    ])?,
  ))
}

/// `callee.method(args...)` as a statement.
pub fn call_method(
  callee: &str,
  method: &str,
  args: std::vec::Vec<typewright::domain::ts_module::expr::Expr>,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, Failure> {
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Expression(
    typewright::domain::ts_module::expr::Expr::method_call(
      name(callee)?,
      typewright::domain::ts_module::member_name::MemberName::new(method)?,
      args,
    ),
  ))
}

/// The generated classic script of `body`.
pub fn script(
  body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
) -> typewright::domain::vectors::script_source::ScriptSource {
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    body,
  );
  typewright::domain::vectors::script_source::ScriptSource::Generated(
    typewright::domain::compile_native::compile_native(&module),
  )
}

/// A session that loads `body`, then runs `kickoffs`, then reads `reads`; the host is an empty
/// document.
pub fn session(
  body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
  kickoffs: std::vec::Vec<typewright::domain::vectors::kickoff::Kickoff>,
  reads: &[&str],
) -> std::result::Result<typewright::domain::vectors::script_session::ScriptSession, Failure> {
  let location =
    typewright::domain::vectors::host::host_location::HostLocation::new("https://example.test/")?;
  std::result::Result::Ok(typewright::domain::vectors::script_session::ScriptSession {
    preludes: std::vec::Vec::new(),
    artifact: script(body),
    stub_modules: std::vec::Vec::new(),
    kickoffs,
    reads: reads
      .iter()
      .map(|read| path(read))
      .collect::<std::result::Result<std::vec::Vec<_>, Failure>>()?,
    host: typewright::domain::vectors::host::host_fixture::HostFixture::empty(location),
  })
}

/// A one-segment global path.
pub fn path(
  root: &str,
) -> std::result::Result<typewright::domain::vectors::global_path::GlobalPath, Failure> {
  path_of(root, &[])
}

/// A global path from a root and its members, in order.
pub fn path_of(
  root: &str,
  members: &[&str],
) -> std::result::Result<typewright::domain::vectors::global_path::GlobalPath, Failure> {
  std::result::Result::Ok(typewright::domain::vectors::global_path::GlobalPath {
    root: ident(root)?,
    members: members
      .iter()
      .map(|member| ident(member))
      .collect::<std::result::Result<std::vec::Vec<_>, Failure>>()?,
  })
}

/// The model's expression type, under a short name for the helpers below.
pub type Expr = typewright::domain::ts_module::expr::Expr;

/// The model's statement type.
pub type Stmt = typewright::domain::ts_module::stmt::Stmt;

/// A string literal.
pub fn text(value: &str) -> Expr {
  Expr::string(value)
}

/// `object.property`.
pub fn dot(object: Expr, property: &str) -> std::result::Result<Expr, Failure> {
  typewright::examples::l0::dot(object, property)
}

/// `object.method(args...)`.
pub fn call(
  object: Expr,
  method: &str,
  args: std::vec::Vec<Expr>,
) -> std::result::Result<Expr, Failure> {
  typewright::examples::l0::call(object, method, args)
}

/// `const binding = init;`
pub fn bind(binding: &str, init: Expr) -> std::result::Result<Stmt, Failure> {
  typewright::examples::l0::bind(binding, std::option::Option::None, init)
}

/// An expression statement.
pub fn run(expression: Expr) -> Stmt {
  typewright::examples::l0::run(expression)
}

/// `left === right`.
pub fn same(left: Expr, right: Expr) -> Expr {
  typewright::examples::l0::eq(left, right)
}

/// `value instanceof class` (the class named by a global).
pub fn instance_of(value: Expr, class: &str) -> std::result::Result<Expr, Failure> {
  std::result::Result::Ok(Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::InstanceOf,
    value,
    name(class)?,
  ))
}

/// `() => { body }`.
pub fn thunk(body: std::vec::Vec<Stmt>) -> Expr {
  Expr::arrow(std::vec![], std::option::Option::None, body)
}

/// `publish('log', globalThis.log + label);`: the statement a listener runs.
pub fn log_label(label: &str) -> std::result::Result<Stmt, Failure> {
  set_global(
    "log",
    Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      dot(name("globalThis")?, "log")?,
      text(label),
    ),
  )
}

/// `<target>.addEventListener(<event>, () => { log += label }, <capture>);`
pub fn listen(
  target: Expr,
  event: &str,
  label: &str,
  capture: bool,
) -> std::result::Result<Stmt, Failure> {
  std::result::Result::Ok(run(call(
    target,
    "addEventListener",
    std::vec![
      text(event),
      thunk(std::vec![log_label(label)?]),
      Expr::boolean(capture),
    ],
  )?))
}

/// `publish('<name>', document.createElement(<tag>));`: a node a kickoff can name.
pub fn node(global: &str, tag: &str) -> std::result::Result<Stmt, Failure> {
  set_global(
    global,
    call(name("document")?, "createElement", std::vec![text(tag)])?,
  )
}

/// `parent.appendChild(child);`
pub fn attach(parent: Expr, child: &str) -> std::result::Result<Stmt, Failure> {
  std::result::Result::Ok(run(call(parent, "appendChild", std::vec![name(child)?])?))
}

/// `(e) => { <body> }`: a listener that takes the event as `e`.
pub fn listener_of(body: std::vec::Vec<Stmt>) -> std::result::Result<Expr, Failure> {
  std::result::Result::Ok(Expr::arrow(
    std::vec![typewright::domain::ts_module::binding::Binding::untyped(
      ident("e")?
    )],
    std::option::Option::None,
    body,
  ))
}

/// A kickoff that dispatches `event` at the global `target`.
pub fn dispatch(
  target: &str,
  event: typewright::domain::vectors::dom_event::DomEvent,
) -> std::result::Result<typewright::domain::vectors::kickoff::Kickoff, Failure> {
  std::result::Result::Ok(typewright::domain::vectors::kickoff::Kickoff::Dispatch {
    target: path(target)?,
    event,
  })
}

/// Runs `body` as a classic script and returns the JSON value of each global in `reads`, in order. A
/// read that is `undefined` fails the helper: a test that wants one reads through the session itself.
pub fn values(
  body: std::vec::Vec<Stmt>,
  reads: &[&str],
) -> std::result::Result<std::vec::Vec<serde_json::Value>, Failure> {
  let outcome = typewright_boa::run_session::run_session(&session(body, std::vec![], reads)?)?;
  outcome
    .values
    .into_iter()
    .map(|row| match row.value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => {
        std::result::Result::Ok(value)
      }
      typewright::domain::vectors::read_value::ReadValue::Undefined => std::result::Result::Err(
        Failure::from(std::format!("`{}` read as undefined", row.path)),
      ),
    })
    .collect()
}

/// The refusal a script's run ends in.
pub fn failure_of(
  body: std::vec::Vec<Stmt>,
) -> std::result::Result<typewright_boa::harness_error::HarnessError, Failure> {
  match typewright_boa::run_session::run_session(&session(body, std::vec![], &[])?) {
    std::result::Result::Err(error) => std::result::Result::Ok(error),
    std::result::Result::Ok(outcome) => std::result::Result::Err(Failure::from(std::format!(
      "expected a failure, got {outcome:?}"
    ))),
  }
}

/// `Promise.resolve().then(() => { body }).catch((e) => { handler })`: runs `body`, and `handler` (which sees the
/// error as `e`) if it throws. A refusal is observed through a promise so the state a failed call leaves behind can
/// still be read afterwards.
pub fn caught(
  body: std::vec::Vec<Stmt>,
  handler: std::vec::Vec<Stmt>,
) -> std::result::Result<Stmt, Failure> {
  let ran = call(
    call(name("Promise")?, "resolve", std::vec![])?,
    "then",
    std::vec![thunk(body)],
  )?;
  std::result::Result::Ok(run(call(ran, "catch", std::vec![listener_of(handler)?])?))
}

/// `publish('<global>', document.createElement(tag))`, with each `(name, value)` set as an attribute.
pub fn element(
  global: &str,
  tag: &str,
  attributes: &[(&str, &str)],
) -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut body = std::vec![node(global, tag)?];
  for (name_, value) in attributes {
    body.push(run(call(
      name(global)?,
      "setAttribute",
      std::vec![text(name_), text(value)],
    )?));
  }
  std::result::Result::Ok(body)
}

/// `parent.appendChild(child)`.
pub fn nest(parent: &str, child: &str) -> std::result::Result<Stmt, Failure> {
  attach(name(parent)?, child)
}

/// `document.body.appendChild(child)`.
pub fn on_page(child: &str) -> std::result::Result<Stmt, Failure> {
  attach(dot(name("document")?, "body")?, child)
}

/// `global.method(selector)`.
pub fn ask(global: &str, method: &str, selector: &str) -> std::result::Result<Expr, Failure> {
  call(name(global)?, method, std::vec![text(selector)])
}

/// `publish('<result>', <expr>)`: the value published as the global `<result>`.
pub fn keep(result: &str, value: Expr) -> std::result::Result<Stmt, Failure> {
  set_global(result, value)
}

/// `publish('<result>', <found> === <expected>)`: the comparison published as the global `<result>`.
pub fn is(result: &str, found: Expr, expected: &str) -> std::result::Result<Stmt, Failure> {
  keep(result, same(found, name(expected)?))
}

/// The JSON value of each global in `results`, after running `body`.
pub fn read(
  body: std::vec::Vec<Stmt>,
  results: &[&str],
) -> std::result::Result<std::vec::Vec<serde_json::Value>, Failure> {
  values(body, results)
}

/// `n` copies of `true`.
pub fn all_true(n: usize) -> std::vec::Vec<serde_json::Value> {
  std::vec![serde_json::json!(true); n]
}

/// `object.property = value;`
pub fn put(object: Expr, property: &str, value: Expr) -> std::result::Result<Stmt, Failure> {
  typewright::examples::l0::set(object, property, value)
}

/// The error name and message `body` throws, after `prelude` has run. A refusal is observed through a promise
/// (`caught`), so the state a failed call leaves behind can still be read by a later statement of the prelude's
/// caller. Fails the test if `body` does not throw.
pub fn refusal(
  prelude: std::vec::Vec<Stmt>,
  body: std::vec::Vec<Stmt>,
) -> std::result::Result<(std::string::String, std::string::String), Failure> {
  let mut all = prelude;
  all.push(caught(
    body,
    std::vec![
      keep("refused_name", dot(name("e")?, "name")?)?,
      keep("refused_message", dot(name("e")?, "message")?)?,
    ],
  )?);
  let found = read(all, &["refused_name", "refused_message"])?;
  match (&found[0], &found[1]) {
    (serde_json::Value::String(kind), serde_json::Value::String(message)) => {
      std::result::Result::Ok((kind.clone(), message.clone()))
    }
    other => std::result::Result::Err(Failure::from(std::format!("the refusal read as {other:?}"))),
  }
}

/// `publish(args...)` as an expression: a call to the host's publish global (`PUBLISH_GLOBAL`, the one
/// spelling the harness installer, this helper and (once step E, an owned deferral, builds it) the oracle's emitted-tree scan share) with exactly
/// the arguments given. `set_global` calls it with a name and a value; a test of a bad name, a bad
/// kind or a missing argument calls it directly, so it can pass what `set_global` forbids.
pub fn publish_call(
  args: std::vec::Vec<typewright::domain::ts_module::expr::Expr>,
) -> std::result::Result<typewright::domain::ts_module::expr::Expr, Failure> {
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::call(
    typewright::domain::ts_module::expr::Expr::ident(ident(
      typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL,
    )?),
    args,
  ))
}

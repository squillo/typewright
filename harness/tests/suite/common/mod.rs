//! Shared test support: build a session from model statements, so no script is hand-written JavaScript.
//!
//! Every script a test runs is a `TsModule` printed by the generator (`compile_native`), never a string
//! literal, because the Rust-only rule forbids new hand JavaScript and `ScriptSource::Legacy` is counted
//! debt, not a place for new scripts.
//!
//! Revision History
//! - 2026-10-23T15:05:33Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T15:20:00Z @AI(typewright-v1 P1): the event-test helpers (`log_label`, `listen`, `node`, `attach`,
//!   `listener_of`, `dispatch`) moved here from `dom_events.rs`, bodies unchanged, so the window tests share
//!   them and no second copy exists.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): now a module of the one `suite` test binary (`tests/suite/main.rs`); the helpers are unchanged.
//! - 2026-10-24T22:20:00Z @AI(typewright-v1 P1): `element`, `nest`, `on_page`, `ask`, `keep`, `is`, `read`, `all_true` (from `dom_selectors`), `put` and `refusal` (from `dom_attributes` and `dom_selectors`, which each had a copy) live here, bodies unchanged.
//! - 2026-10-24T20:45:00Z @AI(typewright-v1 P1): `caught` moved here from `dom_attributes.rs` (the selector tests share it), body unchanged.
//! - 2026-11-05T14:33:00Z @AI(typewright-v1 D0): the submodules `example_pages` (the eight examples' test pages) and `round_trip` (the shared `vector`, `accept`, `printed`) are declared; no existing helper changed.
//! - 2026-11-05T15:06:07Z @AI(typewright-v1 D0): R-e. `name`, `dot`, `call`, `bind`, `run`, `same` and `put` delegate to the one kit `typewright::examples::l0` (`id`, `dot`, `call`, `bind` with no annotation, `run`, `eq`, `set`), so no second copy of those builders exists. Signatures and behaviour unchanged; no test body or expected value changed.
//! - 2026-11-08T22:38:41Z @AI(typewright-v1 A2, lane C): `set_global` now publishes through the host's `publish` capability (`publish('x', value);`, name checked at build time) instead of assigning `globalThis.x`; signature unchanged. NEW `publish_call`. The docs of `set_global`, `log_label`, `node`, `element`, `keep` and `is` say so.
//! - 2026-11-09T01:52:51Z @AI(typewright-v1 A2 verify M2, applied by the orchestrator): the `publish_call` doc no longer says the oracle's emitted-tree scan already shares the spelling (step E, an owned deferral, is not built).
//! - 2026-11-15T07:55:00Z @AI(typewright-v1 TW-12): `session`, `values`, `failure_of`, `set_global`, `publish_call`, `caught` and `refusal` forward to the public kit (`typewright_boa::kit`), which is now the one home of that logic; their signatures and every call site are unchanged.
//! - 2026-11-15T08:40:00Z @AI(typewright-v1 TW-12): eleven more helpers forward to the kit (`call_method`, `instance_of`, `listener_of`, `node`, `attach`, `nest`, `on_page`, `element`, `dispatch`, `log_label`, `listen`); signatures and call sites unchanged.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T00:22:50Z @AI(typewright-v1 house rules, on the owner's word "fix it please"): `#![allow(dead_code)]` removed: the harness tests are one `suite` binary, so every helper here is used and nothing needs the allowance (clippy -D warnings is clean without it); no test or expected value changed.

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
  typewright_boa::kit::set_global::set_global(property, value)
}

/// `callee.method(args...)` as a statement.
pub fn call_method(
  callee: &str,
  method: &str,
  args: std::vec::Vec<typewright::domain::ts_module::expr::Expr>,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, Failure> {
  typewright_boa::kit::call_method::call_method(callee, method, args)
}

/// The generated classic script of `body`.
pub fn script(
  body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
) -> typewright::domain::vectors::script_source::ScriptSource {
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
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
  kickoffs
    .into_iter()
    .fold(
      typewright_boa::kit::session_builder::SessionBuilder::classic(body),
      |builder, kickoff| builder.kickoff(kickoff),
    )
    .reads(reads)
    .build()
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
  typewright_boa::kit::instance_of::instance_of(value, class)
}

/// `() => { body }`.
pub fn thunk(body: std::vec::Vec<Stmt>) -> Expr {
  Expr::arrow(std::vec![], std::option::Option::None, body)
}

/// `publish('log', globalThis.log + label);`: the statement a listener runs.
pub fn log_label(label: &str) -> std::result::Result<Stmt, Failure> {
  typewright_boa::kit::log_label::log_label(label)
}

/// `<target>.addEventListener(<event>, () => { log += label }, <capture>);`
pub fn listen(
  target: Expr,
  event: &str,
  label: &str,
  capture: bool,
) -> std::result::Result<Stmt, Failure> {
  typewright_boa::kit::listen::listen(target, event, label, capture)
}

/// `publish('<name>', document.createElement(<tag>));`: a node a kickoff can name.
pub fn node(global: &str, tag: &str) -> std::result::Result<Stmt, Failure> {
  typewright_boa::kit::node::node(global, tag)
}

/// `parent.appendChild(child);`
pub fn attach(parent: Expr, child: &str) -> std::result::Result<Stmt, Failure> {
  typewright_boa::kit::attach::attach(parent, child)
}

/// `(e) => { <body> }`: a listener that takes the event as `e`.
pub fn listener_of(body: std::vec::Vec<Stmt>) -> std::result::Result<Expr, Failure> {
  typewright_boa::kit::listener_of::listener_of(body)
}

/// A kickoff that dispatches `event` at the global `target`.
pub fn dispatch(
  target: &str,
  event: typewright::domain::vectors::dom_event::DomEvent,
) -> std::result::Result<typewright::domain::vectors::kickoff::Kickoff, Failure> {
  typewright_boa::kit::dispatch::dispatch(target, event)
}

/// Runs `body` as a classic script and returns the JSON value of each global in `reads`, in order. A
/// read that is `undefined` fails the helper: a test that wants one reads through the session itself.
pub fn values(
  body: std::vec::Vec<Stmt>,
  reads: &[&str],
) -> std::result::Result<std::vec::Vec<serde_json::Value>, Failure> {
  typewright_boa::kit::read_values::read_values(&session(body, std::vec![], reads)?)
}

/// The refusal a script's run ends in.
pub fn failure_of(
  body: std::vec::Vec<Stmt>,
) -> std::result::Result<typewright_boa::harness_error::HarnessError, Failure> {
  typewright_boa::kit::refusal_of::refusal_of(&session(body, std::vec![], &[])?)
}

/// `Promise.resolve().then(() => { body }).catch((e) => { handler })`: runs `body`, and `handler` (which sees the
/// error as `e`) if it throws. A refusal is observed through a promise so the state a failed call leaves behind can
/// still be read afterwards.
pub fn caught(
  body: std::vec::Vec<Stmt>,
  handler: std::vec::Vec<Stmt>,
) -> std::result::Result<Stmt, Failure> {
  typewright_boa::kit::caught::caught(body, handler)
}

/// `publish('<global>', document.createElement(tag))`, with each `(name, value)` set as an attribute.
pub fn element(
  global: &str,
  tag: &str,
  attributes: &[(&str, &str)],
) -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  typewright_boa::kit::element::element(global, tag, attributes)
}

/// `parent.appendChild(child)`.
pub fn nest(parent: &str, child: &str) -> std::result::Result<Stmt, Failure> {
  typewright_boa::kit::nest::nest(parent, child)
}

/// `document.body.appendChild(child)`.
pub fn on_page(child: &str) -> std::result::Result<Stmt, Failure> {
  typewright_boa::kit::on_page::on_page(child)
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
  typewright_boa::kit::thrown::thrown(prelude, body)
}

/// `publish(args...)` as an expression: a call to the host's publish global (`PUBLISH_GLOBAL`, the one
/// spelling the harness installer, this helper and (once step E, an owned deferral, builds it) the oracle's emitted-tree scan share) with exactly
/// the arguments given. `set_global` calls it with a name and a value; a test of a bad name, a bad
/// kind or a missing argument calls it directly, so it can pass what `set_global` forbids.
pub fn publish_call(
  args: std::vec::Vec<typewright::domain::ts_module::expr::Expr>,
) -> std::result::Result<typewright::domain::ts_module::expr::Expr, Failure> {
  typewright_boa::kit::publish_call::publish_call(args)
}

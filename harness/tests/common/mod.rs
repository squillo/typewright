//! Shared test support: build a session from model statements, so no script is hand-written JavaScript.
//!
//! Every script a test runs is a `TsModule` printed by the generator (`compile_native`), never a string
//! literal, because the Rust-only rule forbids new hand JavaScript and `ScriptSource::Legacy` is counted
//! debt, not a place for new scripts.
//!
//! Revision History
//! - 2026-10-23T15:05:33Z @AI(PRD-875-EXT P1): NEW.

// This module is compiled separately into every test target, and each target uses only some of the helpers:
// an unused one is expected here, so this is the one place `dead_code` is allowed.
#![allow(dead_code)]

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
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::ident(ident(
    name,
  )?))
}

/// `globalThis.property = value;` as a statement.
pub fn set_global(
  property: &str,
  value: typewright::domain::ts_module::expr::Expr,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, Failure> {
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Expression(
    typewright::domain::ts_module::expr::Expr::assign(
      typewright::domain::ts_module::reference::Reference::member(
        name("globalThis")?,
        typewright::domain::ts_module::member_name::MemberName::new(property)?,
      ),
      value,
    ),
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
  std::result::Result::Ok(Expr::member(
    object,
    typewright::domain::ts_module::member_name::MemberName::new(property)?,
  ))
}

/// `object.method(args...)`.
pub fn call(
  object: Expr,
  method: &str,
  args: std::vec::Vec<Expr>,
) -> std::result::Result<Expr, Failure> {
  std::result::Result::Ok(Expr::method_call(
    object,
    typewright::domain::ts_module::member_name::MemberName::new(method)?,
    args,
  ))
}

/// `const binding = init;`
pub fn bind(binding: &str, init: Expr) -> std::result::Result<Stmt, Failure> {
  std::result::Result::Ok(Stmt::Const {
    binding: typewright::domain::ts_module::binding::Binding::untyped(ident(binding)?),
    init,
  })
}

/// An expression statement.
pub fn run(expression: Expr) -> Stmt {
  Stmt::Expression(expression)
}

/// `left === right`.
pub fn same(left: Expr, right: Expr) -> Expr {
  Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::StrictEquals,
    left,
    right,
  )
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

//! Shared test support: build a session from model statements, so no script is hand-written JavaScript.
//!
//! Every script a test runs is a `TsModule` printed by the generator (`compile_native`), never a string
//! literal, because the Rust-only rule forbids new hand JavaScript and `ScriptSource::Legacy` is counted
//! debt, not a place for new scripts.
//!
//! Revision History
//! - 2026-10-23T15:05:33Z @AI(PRD-875-EXT P1): NEW.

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

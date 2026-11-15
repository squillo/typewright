//! `call_method`: a method call on a global, as a statement.
//!
//! Promoted from the harness suite's own helpers (PRD-875-EXT TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(PRD-875-EXT TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.

/// `callee.method(args...);`, where `callee` is a global name.
pub fn call_method(
  callee: &str,
  method: &str,
  args: std::vec::Vec<typewright::domain::ts_module::expr::Expr>,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, typewright::examples::l0::Failure>
{
  std::result::Result::Ok(typewright::examples::l0::run(
    typewright::examples::l0::call(typewright::examples::l0::id(callee)?, method, args)?,
  ))
}

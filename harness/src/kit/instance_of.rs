//! `instance_of`: an \`instanceof\` test against a class named by a global.
//!
//! Promoted from the harness suite's own helpers (PRD-875-EXT TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(PRD-875-EXT TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.

/// `value instanceof class`.
pub fn instance_of(
  value: typewright::domain::ts_module::expr::Expr,
  class: &str,
) -> std::result::Result<typewright::domain::ts_module::expr::Expr, typewright::examples::l0::Failure>
{
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::InstanceOf,
    value,
    typewright::examples::l0::id(class)?,
  ))
}

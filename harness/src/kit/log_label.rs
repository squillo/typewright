//! `log_label`: the statement a listener runs to record that it ran.
//!
//! Promoted from the harness suite's own helpers (typewright-v1 TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(typewright-v1 TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `publish('log', globalThis.log + '<label>');`: appends `label` to the global `log`, which the test seeds
/// with a string and reads back to see which listeners ran, and in what order.
pub fn log_label(
  label: &str,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, typewright::examples::l0::Failure>
{
  crate::kit::set_global::set_global(
    "log",
    typewright::domain::ts_module::expr::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      typewright::examples::l0::dot(typewright::examples::l0::id("globalThis")?, "log")?,
      typewright::domain::ts_module::expr::Expr::string(label),
    ),
  )
}

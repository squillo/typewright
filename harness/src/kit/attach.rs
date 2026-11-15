//! `attach`: append a node, named by a global, to a parent expression.
//!
//! Promoted from the harness suite's own helpers (PRD-875-EXT TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(PRD-875-EXT TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.

/// `parent.appendChild(child);`
pub fn attach(
  parent: typewright::domain::ts_module::expr::Expr,
  child: &str,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, typewright::examples::l0::Failure>
{
  std::result::Result::Ok(typewright::examples::l0::run(
    typewright::examples::l0::call(
      parent,
      "appendChild",
      std::vec![typewright::examples::l0::id(child)?],
    )?,
  ))
}

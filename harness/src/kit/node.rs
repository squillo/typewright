//! `node`: a new element published under a global, so a kickoff or a later statement can name it.
//!
//! Promoted from the harness suite's own helpers (PRD-875-EXT TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(PRD-875-EXT TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.

/// `publish('<global>', document.createElement('<tag>'));`
pub fn node(
  global: &str,
  tag: &str,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, typewright::examples::l0::Failure>
{
  crate::kit::set_global::set_global(
    global,
    typewright::examples::l0::call(
      typewright::examples::l0::id("document")?,
      "createElement",
      std::vec![typewright::domain::ts_module::expr::Expr::string(tag)],
    )?,
  )
}

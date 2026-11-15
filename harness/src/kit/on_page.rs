//! `on_page`: append a published node to the document body.
//!
//! Promoted from the harness suite's own helpers (PRD-875-EXT TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(PRD-875-EXT TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.

/// `document.body.appendChild(child);`
pub fn on_page(
  child: &str,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, typewright::examples::l0::Failure>
{
  crate::kit::attach::attach(
    typewright::examples::l0::dot(typewright::examples::l0::id("document")?, "body")?,
    child,
  )
}

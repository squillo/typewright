//! `listen`: register a listener that records its label in the global \`log\`.
//!
//! Promoted from the harness suite's own helpers (typewright-v1 TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(typewright-v1 TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `target.addEventListener('<event>', () => { <log_label(label)> }, <capture>);`
pub fn listen(
  target: typewright::domain::ts_module::expr::Expr,
  event: &str,
  label: &str,
  capture: bool,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, typewright::examples::l0::Failure>
{
  std::result::Result::Ok(typewright::examples::l0::run(
    typewright::examples::l0::call(
      target,
      "addEventListener",
      std::vec![
        typewright::domain::ts_module::expr::Expr::string(event),
        typewright::domain::ts_module::expr::Expr::arrow(
          std::vec![],
          std::option::Option::None,
          std::vec![crate::kit::log_label::log_label(label)?],
        ),
        typewright::domain::ts_module::expr::Expr::boolean(capture),
      ],
    )?,
  ))
}

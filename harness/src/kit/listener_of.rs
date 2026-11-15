//! `listener_of`: a listener that takes the event as \`e\`.
//!
//! Promoted from the harness suite's own helpers (PRD-875-EXT TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(PRD-875-EXT TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.

/// `(e) => { body }`.
pub fn listener_of(
  body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
) -> std::result::Result<typewright::domain::ts_module::expr::Expr, typewright::examples::l0::Failure>
{
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::arrow(
    std::vec![typewright::domain::ts_module::binding::Binding::untyped(
      typewright::domain::js_literal::js_ident::JsIdent::new("e")?,
    )],
    std::option::Option::None,
    body,
  ))
}

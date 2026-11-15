//! `element`: a new element with attributes, published under a global.
//!
//! Promoted from the harness suite's own helpers (PRD-875-EXT TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(PRD-875-EXT TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.

/// `publish('<global>', document.createElement('<tag>'));` then one `setAttribute` per `(name, value)`, in order.
pub fn element(
  global: &str,
  tag: &str,
  attributes: &[(&str, &str)],
) -> std::result::Result<
  std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
  typewright::examples::l0::Failure,
> {
  let mut body = std::vec![crate::kit::node::node(global, tag)?];
  for (name, value) in attributes {
    body.push(typewright::examples::l0::run(
      typewright::examples::l0::call(
        typewright::examples::l0::id(global)?,
        "setAttribute",
        std::vec![
          typewright::domain::ts_module::expr::Expr::string(name),
          typewright::domain::ts_module::expr::Expr::string(value)
        ],
      )?,
    ));
  }
  std::result::Result::Ok(body)
}

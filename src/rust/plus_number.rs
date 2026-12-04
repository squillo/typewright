//! Add two numeric values.
//!
//! Revision History
//! - 2026-12-03T21:24:35Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.

impl<'s> crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber> {
  /// Add two numbers. Each operand is evaluated once, left to right.
  pub fn plus_number(&self, other: &Self) -> Self {
    Self::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Add,
        self.expr().clone(),
        other.expr().clone(),
      ),
      [self.refs(), other.refs()].concat(),
    )
  }
}

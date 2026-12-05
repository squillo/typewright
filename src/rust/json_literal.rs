//! `Block::json_number`: an integer literal as a `JsonNumber`.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `value`, an integer literal, as a `JsonNumber`: every `i32` is finite.
  pub fn json_number(
    &self,
    value: i32,
  ) -> crate::rust::ex::Ex<'s, crate::rust::json_number::JsonNumber> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::number(f64::from(value)),
      std::vec::Vec::new(),
    )
  }
}

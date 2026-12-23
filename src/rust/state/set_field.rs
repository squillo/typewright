//! `Block::set_field`: writes one field of a state record in place.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): `set_field`'s value is a `&dyn Given<'s, F>`, so a bare `null` is written into a `P | null` field; a value of exactly the field's type passes as before and the printed write is unchanged.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `state.field = value;`: writes `value`, given where the field's type is wanted (`Given`), into the field: a
  /// value of the field's type exactly, or a bare `null` where the field is `P | null`. Lift a value to a nullable
  /// field's type with `or_null`, or to a wider one with `widen`.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when the record or the value reads a declaration whose scope has closed.
  pub fn set_field<F: crate::rust::ty::Ty>(
    &mut self,
    field: &crate::rust::state_field::StateField<'s, F>,
    value: &dyn crate::rust::given::Given<'s, F>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    let refs = [field.refs(), value.refs()].concat();
    self.push(
      crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::assign(field.place(), value.expr().clone()),
      ),
      &refs,
    )
  }
}

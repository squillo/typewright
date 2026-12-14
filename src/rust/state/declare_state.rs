//! `Block::state`: declares a state record from an object literal that gives every field.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T14:02:23Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): `state`'s documentation says `StateMismatch` is the backstop of a `StateDecl` whose seal was bypassed through `__private`, which a record declared with `state_record!` never reaches; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `const name: { field: T; ... } = { field: value, ... };`: declares the state record `S` built from `init`, a
  /// literal of `S`'s struct that gives every field its value, and returns its handle. The `const` is annotated with
  /// the object type of the fields, so a field that starts `null` keeps its declared type.
  ///
  /// # Errors
  ///
  /// Whatever `S`'s declaration refuses (`StateShape`); `StateMismatch` when `S` gives a literal that is not its
  /// shape, which only a `StateDecl` whose seal was bypassed through `__private` can do (`state_record!` writes the
  /// shape and the literal from one list of fields): the check is that bypass's backstop; `OutOfScope` for a value
  /// that reads a closed scope; the identifier check's refusal and `Redeclared` for the name.
  pub fn state<S: crate::rust::state_decl::StateDecl>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    init: S::With<crate::rust::state_value::StateValue<'s>>,
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::state::State<S>>,
    crate::error::build_error::BuildError,
  > {
    let shape = crate::rust::state_shape::StateShape::of::<S>()?;
    let mut literal = crate::rust::state_literal::StateLiteral::new();
    S::literal(&init, &mut literal);
    let object = literal.object(&shape)?;
    self.scope.check(literal.refs())?;
    let (binding, state) = self.parameter::<crate::rust::state::State<S>>(name)?;
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding,
        init: object,
      },
      literal.refs(),
    )?;
    std::result::Result::Ok(state)
  }
}

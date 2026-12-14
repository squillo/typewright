//! `StateField<'s, F>`: one field of a state record, the place it is read and written at.
//!
//! A state record's field set is closed and every field holds a value from construction, since the object literal
//! gives each one (`Block::state`) and nothing removes one. So `get` reads `state.field` typed `F` exactly, with
//! no guard, as a keyed record's typed key does (the owner's rulings "Typed key, no guard" and "Read and write"), and
//! `Block::set_field` writes `state.field = value;` with a value of type `F` exactly. Only `Ex<State<S>>::places`
//! makes one, by the field's Rust name, so a field the record does not have is a Rust error.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T14:02:02Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): `of`'s documentation says its check is the backstop of a `StateDecl` whose seal was bypassed through `__private`, which a record declared with `state_record!` never reaches; no code changed.

/// One field of a state record, typed `F`.
pub struct StateField<'s, F: crate::rust::ty::Ty> {
  object: crate::domain::ts_module::expr::Expr,
  member: crate::domain::ts_module::member_name::MemberName,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(F) -> F>,
}

impl<'s, F: crate::rust::ty::Ty> StateField<'s, F> {
  /// The field `name` of `object`, typed `F`; `state_record!`'s `places` calls this for each field it declares.
  ///
  /// # Errors
  ///
  /// `StateMismatch` when `S` declares no field `name` of type `F`, so a declaration cannot read a field it does not
  /// have, or at another type. `state_record!` asks for each field at its own name and type, so a program written
  /// through it never reaches this refusal; only a `StateDecl` whose seal was bypassed through `__private` does, and
  /// the check is that bypass's backstop. Whatever `S`'s declaration refuses (`StateShape`).
  pub fn of<S: crate::rust::state_decl::StateDecl>(
    object: &crate::rust::ex::Ex<'s, crate::rust::state::State<S>>,
    name: &str,
  ) -> std::result::Result<StateField<'s, F>, crate::error::build_error::BuildError> {
    if !crate::rust::state_shape::StateShape::of::<S>()?.has::<F>(name) {
      return std::result::Result::Err(crate::error::build_error::BuildError::StateMismatch {
        field: std::string::String::from(name),
      });
    }
    std::result::Result::Ok(StateField {
      object: object.expr().clone(),
      member: crate::domain::ts_module::member_name::MemberName::new(name)?,
      refs: object.refs().to_vec(),
      brand: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    })
  }

  /// `state.field`: the field's value, typed `F` exactly.
  pub fn get(&self) -> crate::rust::ex::Ex<'s, F> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::member(self.object.clone(), self.member.clone()),
      self.refs.clone(),
    )
  }

  /// The place `state.field`, which `Block::set_field` assigns.
  pub(crate) fn place(&self) -> crate::domain::ts_module::reference::Reference {
    crate::domain::ts_module::reference::Reference::member(self.object.clone(), self.member.clone())
  }

  /// The declarations the field's object reads.
  pub(crate) fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    &self.refs
  }
}

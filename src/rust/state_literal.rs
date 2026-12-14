//! `StateLiteral`: the values a state record's object literal gives its fields, in the order they were given.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T14:02:14Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): `object`'s documentation says its check is the backstop of a `StateDecl` whose seal was bypassed through `__private`, which a record declared with `state_record!` never reaches; no code changed.

/// The values of a state record's object literal, collected by `StateDecl::literal`.
pub struct StateLiteral {
  given: std::vec::Vec<(std::string::String, std::any::TypeId)>,
  values: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
}

impl StateLiteral {
  /// An empty literal.
  pub(crate) fn new() -> StateLiteral {
    StateLiteral {
      given: std::vec::Vec::new(),
      values: std::vec::Vec::new(),
      refs: std::vec::Vec::new(),
    }
  }

  /// Gives the field `name` the value `value`, of marker `F`.
  pub fn field<'s, F: crate::rust::ty::Ty>(
    &mut self,
    name: &str,
    value: &crate::rust::ex::Ex<'s, F>,
  ) {
    self
      .given
      .push((std::string::String::from(name), std::any::TypeId::of::<F>()));
    self.values.push(value.expr().clone());
    self.refs.extend(value.refs().iter().cloned());
  }

  /// The object literal of the values, checked to give each of `shape`'s fields once, in order, at its marker.
  ///
  /// `state_record!` writes the shape and the literal from one list of fields, so a program written through it never
  /// reaches this refusal; only a `StateDecl` whose seal was bypassed through `__private` does, and the check is that
  /// bypass's backstop.
  ///
  /// # Errors
  ///
  /// `StateMismatch` naming the first field given that the shape does not have there, or the first field not given.
  pub(crate) fn object(
    &self,
    shape: &crate::rust::state_shape::StateShape,
  ) -> std::result::Result<
    crate::domain::ts_module::expr::Expr,
    crate::error::build_error::BuildError,
  > {
    let declared = shape.fields();
    for (index, given) in self.given.iter().enumerate() {
      if declared.get(index) != std::option::Option::Some(given) {
        return std::result::Result::Err(crate::error::build_error::BuildError::StateMismatch {
          field: given.0.clone(),
        });
      }
    }
    if let std::option::Option::Some((missing, _)) = declared.get(self.given.len()) {
      return std::result::Result::Err(crate::error::build_error::BuildError::StateMismatch {
        field: missing.clone(),
      });
    }
    std::result::Result::Ok(crate::domain::ts_module::expr::Expr::object(
      self
        .given
        .iter()
        .map(|(name, _)| name.as_str())
        .zip(self.values.iter().cloned())
        .collect(),
    )?)
  }

  /// The declarations the values read.
  pub(crate) fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    &self.refs
  }
}

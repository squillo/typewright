//! `Nullable<P>`: `P | null`, one level deep, and what can be asked of it.
//!
//! `P` must be `NonNull`, so `T | null | null` has no spelling. The only things a nullable offers
//! are the null test and the comparison with a non-null value; reading a member through it is not
//! offered, which is what makes "call a method on a possibly-null value" a compile error in Rust
//! where TypeScript only warns under `strictNullChecks`. A guard (`Block::guard_not_null`,
//! `Block::guard_instance_of`) is the way to a non-null handle.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `is_null` and `strict_eq_value`.
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): `strict_ne_value`, for the `play` listener's
//!   `getAttribute(..) !== 'true'`.
//! - 2026-11-19T01:07:53Z @AI(PRD-875-EXT TW-11, on Scott's word "Yes, spell all three"): the spelling test's unspelled example is `EventTarget`, `string` having a spelling now; it still expects `None`.

/// `P | null`.
#[derive(Debug)]
pub struct Nullable<P>(std::marker::PhantomData<fn() -> P>);

impl<P: crate::domain::typed::non_null::NonNull> crate::domain::typed::seal::Seal for Nullable<P> {}

impl<P: crate::domain::typed::non_null::NonNull> crate::domain::typed::ty::Ty for Nullable<P> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    <P as crate::domain::typed::ty::Ty>::ts_type()
      .map(crate::domain::ts_module::types::TsType::or_null)
  }
}

impl<'s, P: crate::domain::typed::non_null::NonNull> crate::domain::typed::ex::Ex<'s, Nullable<P>> {
  /// `self === null`.
  pub fn is_null(
    &self,
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean> {
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        self.expr().clone(),
        crate::domain::ts_module::expr::Expr::null(),
      ),
      self.refs().to_vec(),
    )
  }

  /// `self === value`, where `value` is a `P` or a subtype of `P` (the comparison TypeScript
  /// accepts: the two types overlap).
  pub fn strict_eq_value<V: crate::domain::typed::extends::Extends<P>>(
    &self,
    value: &crate::domain::typed::ex::Ex<'s, V>,
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean> {
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        self.expr().clone(),
        value.expr().clone(),
      ),
      [self.refs(), value.refs()].concat(),
    )
  }

  /// `self !== value`, where `value` is a `P` or a subtype of `P`.
  pub fn strict_ne_value<V: crate::domain::typed::extends::Extends<P>>(
    &self,
    value: &crate::domain::typed::ex::Ex<'s, V>,
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean> {
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
        self.expr().clone(),
        value.expr().clone(),
      ),
      [self.refs(), value.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_nullable_spells_its_inner_type_or_null() {
    // Test: `Nullable<Element>` spells `Element | null`, and a nullable of an unspelled type spells
    // nothing.
    // Justification: an annotation is derived from here and must be the union the model prints.
    std::assert_eq!(
      <super::Nullable<crate::domain::typed::element::Element> as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::or_null(
        crate::domain::ts_module::types::TsType::Dom(
          crate::domain::ts_module::dom_interface::DomInterface::Element
        )
      ))
    );
    std::assert_eq!(
      <super::Nullable<crate::domain::typed::event_target::EventTarget> as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}

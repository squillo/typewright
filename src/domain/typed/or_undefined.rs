//! `OrUndefined<P>`: `P | undefined`, one level deep, and what can be asked of it.
//!
//! The type of a read that may find nothing: an array element by a run-time index (`TsArray::index`). Like
//! `Nullable`, it offers no member of `P`. It offers the test against `undefined`, and `Block::guard_defined` is
//! the way to a `P`. `P` must be `NonNull` and this type is not `NonNull` itself, so neither `P | undefined |
//! undefined` nor `P | undefined | null` has a spelling, and a guard always gives back a plain `P`.
//!
//! Revision History
//! - 2026-11-18T21:50:53Z @AI(PRD-875-EXT TW-11, typed index, on Scott's ruling "Typed index + Trusted Types"): NEW.

/// `P | undefined`.
#[derive(Debug)]
pub struct OrUndefined<P>(std::marker::PhantomData<fn() -> P>);

impl<P: crate::domain::typed::non_null::NonNull> crate::domain::typed::seal::Seal
  for OrUndefined<P>
{
}

impl<P: crate::domain::typed::non_null::NonNull> crate::domain::typed::ty::Ty for OrUndefined<P> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    <P as crate::domain::typed::ty::Ty>::ts_type().map(|inner| {
      crate::domain::ts_module::types::TsType::union(
        inner,
        crate::domain::ts_module::types::TsType::Undefined,
      )
    })
  }
}

impl<'s, P: crate::domain::typed::non_null::NonNull>
  crate::domain::typed::ex::Ex<'s, OrUndefined<P>>
{
  /// `self === undefined`.
  pub fn is_undefined(
    &self,
  ) -> crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean> {
    crate::domain::typed::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        self.expr().clone(),
        crate::domain::ts_module::expr::Expr::undefined(),
      ),
      self.refs().to_vec(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_or_undefined_spells_its_inner_type_or_undefined() {
    // Test: `OrUndefined<Element>` spells `Element | undefined`, and one of an unspelled type spells nothing.
    // Justification: an annotation is derived from here and must be the union the model prints, `undefined` on
    // the right as `null` is in `Nullable`.
    std::assert_eq!(
      <super::OrUndefined<crate::domain::typed::element::Element> as crate::domain::typed::ty::Ty>::ts_type(),
      <crate::domain::typed::element::Element as crate::domain::typed::ty::Ty>::ts_type().map(|inner| {
        crate::domain::ts_module::types::TsType::union(
          inner,
          crate::domain::ts_module::types::TsType::Undefined,
        )
      })
    );
    std::assert!(
      <super::OrUndefined<crate::domain::typed::element::Element> as crate::domain::typed::ty::Ty>::ts_type()
        .is_some()
    );
    std::assert_eq!(
      <super::OrUndefined<crate::domain::typed::event_target::EventTarget> as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}

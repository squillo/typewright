//! `Nullable<P>`: `P | null`, one level deep, and what can be asked of it.
//!
//! `P` must be `NonNull`, so `T | null | null` has no spelling. The only things a nullable offers
//! are the null test, the comparison with a non-null value and a fallback (`unwrap_or`, `or`);
//! reading a member through it is not offered, which is what makes "call a method on a
//! possibly-null value" a compile error in Rust where TypeScript only warns under
//! `strictNullChecks`. A guard (`Block::guard_not_null`, `Block::guard_instance_of`) is the way to
//! a non-null handle, and `unwrap_or` to a non-null value. `chain`, on a declared name of it, is the
//! way to read through it: `x?.url`, `x?.trim()`, `x?.[i]`, `f?.(a)`, built on a handle of `x` as a
//! `P`, whose value is always `T | undefined`, never a plain `T`, so it is tested or given a
//! fallback before use too.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `is_null` and `strict_eq_value`.
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): `strict_ne_value`, for the `play` listener's
//!   `getAttribute(..) !== 'true'`.
//! - 2026-11-19T01:07:53Z @AI(typewright-v1 TW-11, on the owner's word "Yes, spell all three"): the spelling test's unspelled example is `EventTarget`, `string` having a spelling now; it still expects `None`.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `local_spelling`, appended last in its `Ty` behind `serde-trace`: `P`'s with `| null`, so a nullable decoded record is spelled `Page | null` where its interface is declared.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `P | null` of the value's spelling with the declarations it names, in every build, in place of `local_spelling`, and `LOCAL`, the value's; the spelling test's unspelled probe, `EventTarget`, is spelled now, so its assertion pins the union of `EventTarget` in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.
//! - 2026-12-29T07:10:16Z @AI(typewright-v1 0.2.0 lane M nullish coalescing, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)"): `unwrap_or` and `or`, appended last in its `Ex` block: `self ?? fallback`, typed `P`, and `self ?? other`, typed as `self` is.
//! - 2026-12-31T16:57:07Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): the module documentation names `chain` (`Var::chain`, for a name whose value may be missing) as the way to read through a nullable.

/// `P | null`.
#[derive(Debug)]
pub struct Nullable<P>(std::marker::PhantomData<fn() -> P>);

impl<P: crate::rust::non_null::NonNull> crate::rust::seal::Seal for Nullable<P> {}

impl<P: crate::rust::non_null::NonNull> crate::rust::ty::Ty for Nullable<P> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(
      <P as crate::rust::ty::Ty>::spelling()?.map(crate::domain::ts_module::types::TsType::or_null),
    )
  }

  const LOCAL: bool = <P as crate::rust::ty::Ty>::LOCAL;
}

impl<'s, P: crate::rust::non_null::NonNull> crate::rust::ex::Ex<'s, Nullable<P>> {
  /// `self === null`.
  pub fn is_null(&self) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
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
  pub fn strict_eq_value<V: crate::rust::extends::Extends<P>>(
    &self,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        self.expr().clone(),
        value.expr().clone(),
      ),
      [self.refs(), value.refs()].concat(),
    )
  }

  /// `self !== value`, where `value` is a `P` or a subtype of `P`.
  pub fn strict_ne_value<V: crate::rust::extends::Extends<P>>(
    &self,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
        self.expr().clone(),
        value.expr().clone(),
      ),
      [self.refs(), value.refs()].concat(),
    )
  }

  /// `self ?? fallback`: the value, or `fallback` when it is `null`. The fallback is a `P`, so the result is one.
  pub fn unwrap_or(&self, fallback: &crate::rust::ex::Ex<'s, P>) -> crate::rust::ex::Ex<'s, P> {
    self.coalesce(fallback)
  }

  /// `self ?? other`: the value, or `other` when it is `null`. `other` may be `null` too, so the result may be.
  pub fn or(&self, other: &Self) -> Self {
    self.coalesce(other)
  }
}

#[diagnostic::do_not_recommend]
impl<P: crate::rust::non_null::NonNull + crate::rust::ambient::Ambient>
  crate::rust::ambient::Ambient for Nullable<P>
{
  type Reach = <P as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_nullable_spells_its_inner_type_or_null() {
    // Test: `Nullable<Element>` spells `Element | null`, and `Nullable<EventTarget>` `EventTarget | null`.
    // Justification: an annotation is derived from here and must be the union the model prints.
    std::assert_eq!(
      <super::Nullable<crate::rust::element::Element> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::or_null(
        crate::domain::ts_module::types::TsType::Dom(
          crate::domain::ts_module::dom_interface::DomInterface::Element
        )
      ))
    );
    std::assert_eq!(
      <super::Nullable<crate::rust::event_target::EventTarget> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::or_null(
        crate::domain::ts_module::types::TsType::Dom(
          crate::domain::ts_module::dom_interface::DomInterface::Lib(
            crate::domain::ts_module::lib_class::LibClass::EventTarget,
          ),
        )
      ))
    );
  }
}

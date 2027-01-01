//! `OrUndefined<P>`: `P | undefined`, one level deep, and what can be asked of it.
//!
//! The type of a read that may find nothing: an array element by a run-time index (`TsArray::index`). Like
//! `Nullable`, it offers no member of `P`. It offers the test against `undefined` and a fallback (`unwrap_or`,
//! `or`); `Block::guard_defined` is the way to a `P` handle, and `unwrap_or` to a `P` value. `P` must be
//! `NonNull` and this type is not `NonNull` itself, so neither `P | undefined | undefined` nor
//! `P | undefined | null` has a spelling, and a guard always gives back a plain `P`. `chain`, on a declared name of
//! it, is the way to read through it: `x?.url`, `x?.trim()`, `x?.[i]`, `f?.(a)`, built on a handle of `x` as a `P`,
//! whose value is always `T | undefined`, never a plain `T`, so it is tested or given a fallback before use too.
//!
//! Revision History
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index, on the owner's ruling "Typed index + Trusted Types"): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `P | undefined` of the value's spelling with the declarations it names, and `LOCAL`, the value's, appended last; the spelling test's unspelled probe, `EventTarget`, is spelled now, so its assertion pins the union of `EventTarget` in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.
//! - 2026-12-29T07:10:16Z @AI(typewright-v1 0.2.0 lane M nullish coalescing, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)"): `unwrap_or` and `or`, appended last in its `Ex` block: `self ?? fallback`, typed `P`, and `self ?? other`, typed as `self` is.
//! - 2026-12-31T16:57:07Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): the module documentation names `chain` (`Var::chain`, for a name whose value may be missing) as the way to read through a value that may be `undefined`.

/// `P | undefined`.
#[derive(Debug)]
pub struct OrUndefined<P>(std::marker::PhantomData<fn() -> P>);

impl<P: crate::rust::non_null::NonNull> crate::rust::seal::Seal for OrUndefined<P> {}

impl<P: crate::rust::non_null::NonNull> crate::rust::ty::Ty for OrUndefined<P> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(<P as crate::rust::ty::Ty>::spelling()?.map(|inner| {
      crate::domain::ts_module::types::TsType::union(
        inner,
        crate::domain::ts_module::types::TsType::Undefined,
      )
    }))
  }

  const LOCAL: bool = <P as crate::rust::ty::Ty>::LOCAL;
}

impl<'s, P: crate::rust::non_null::NonNull> crate::rust::ex::Ex<'s, OrUndefined<P>> {
  /// `self === undefined`.
  pub fn is_undefined(&self) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        self.expr().clone(),
        crate::domain::ts_module::expr::Expr::undefined(),
      ),
      self.refs().to_vec(),
    )
  }

  /// `self ?? fallback`: the value, or `fallback` when it is `undefined`. The fallback is a `P`, so the result is one.
  pub fn unwrap_or(&self, fallback: &crate::rust::ex::Ex<'s, P>) -> crate::rust::ex::Ex<'s, P> {
    self.coalesce(fallback)
  }

  /// `self ?? other`: the value, or `other` when it is `undefined`. `other` may be `undefined` too, so the result may
  /// be.
  pub fn or(&self, other: &Self) -> Self {
    self.coalesce(other)
  }
}

#[diagnostic::do_not_recommend]
impl<P: crate::rust::non_null::NonNull + crate::rust::ambient::Ambient>
  crate::rust::ambient::Ambient for OrUndefined<P>
{
  type Reach = <P as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_or_undefined_spells_its_inner_type_or_undefined() {
    // Test: `OrUndefined<Element>` spells `Element | undefined`, and `OrUndefined<EventTarget>`
    // `EventTarget | undefined`.
    // Justification: an annotation is derived from here and must be the union the model prints, `undefined` on
    // the right as `null` is in `Nullable`.
    std::assert_eq!(
      <super::OrUndefined<crate::rust::element::Element> as crate::rust::ty::Ty>::ts_type(),
      <crate::rust::element::Element as crate::rust::ty::Ty>::ts_type().map(|inner| {
        crate::domain::ts_module::types::TsType::union(
          inner,
          crate::domain::ts_module::types::TsType::Undefined,
        )
      })
    );
    std::assert!(
      <super::OrUndefined<crate::rust::element::Element> as crate::rust::ty::Ty>::ts_type()
        .is_some()
    );
    std::assert_eq!(
      <super::OrUndefined<crate::rust::event_target::EventTarget> as crate::rust::ty::Ty>::ts_type(
      ),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
        crate::domain::ts_module::types::TsType::Dom(
          crate::domain::ts_module::dom_interface::DomInterface::Lib(
            crate::domain::ts_module::lib_class::LibClass::EventTarget,
          ),
        ),
        crate::domain::ts_module::types::TsType::Undefined,
      ))
    );
  }
}

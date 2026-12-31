//! Types a value arrow can return. Its block cannot issue a bare return.
//!
//! Revision History
//! - 2026-11-28T20:38:57Z @AI(typewright-v1 iteration landing I2, on the owner's ruling "Expression body when it can"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): a class marker is spelled `typeof C`, so the test's `ClassOf<Element>` has a spelling (`is_some`, where it was `is_none`).
//! - 2026-12-30T17:49:40Z @AI(typewright-v1 0.2.0 Phase D step (b), value guards, on the owner's ruling "Value guards (Recommended)"): the trait's doc names the value guards a block of a `ValueTy` offers.
//! - 2026-12-30T19:32:29Z @AI(typewright-v1 0.2.0 Phase D step (b), TsRecord NonNull for the web i18n store, on the owner's ruling "Make it NonNull (Recommended)"): `TsRecord`'s own impl is removed: the blanket impl over `NonNull` covers it.

/// A typed value other than `void`. Only a void block has the guards that return nothing; a block of a `ValueTy`
/// gives its value early instead (`give_if`, `guard_not_null_or`).
pub trait ValueTy: crate::rust::ty::Ty {}

impl<T: crate::rust::non_null::NonNull> ValueTy for T {}
impl<T: crate::rust::non_null::NonNull> ValueTy for crate::rust::nullable::Nullable<T> {}
impl<T: crate::rust::non_null::NonNull> ValueTy for crate::rust::or_undefined::OrUndefined<T> {}
impl ValueTy for crate::rust::unknown::Unknown {}
impl<T: crate::rust::ty::Ty> ValueTy for crate::rust::ts_map::TsMap<T> {}
#[cfg(feature = "dom-core")]
impl<C: crate::rust::instance_class::InstanceClass> ValueTy for crate::rust::class_of::ClassOf<C> {}

#[cfg(test)]
mod tests {
  #[test]
  fn a_returned_value_can_still_need_narrowing() {
    // Test: nullable, optional, unknown and collection results all satisfy the value bound.
    // Justification: excluding void must preserve the value types a caller can return or narrow.
    fn value<T: super::ValueTy>() -> std::option::Option<crate::domain::ts_module::types::TsType> {
      T::ts_type()
    }
    type N = crate::rust::ts_number::TsNumber;
    std::assert!(value::<crate::rust::nullable::Nullable<N>>().is_some());
    std::assert!(value::<crate::rust::or_undefined::OrUndefined<N>>().is_some());
    std::assert!(value::<crate::rust::unknown::Unknown>().is_some());
    std::assert!(value::<crate::rust::ts_record::TsRecord<N>>().is_some());
    std::assert!(value::<crate::rust::ts_map::TsMap<N>>().is_some());
    #[cfg(feature = "dom-core")]
    std::assert!(
      value::<crate::rust::class_of::ClassOf<crate::rust::element::Element>>().is_some()
    );
  }
}

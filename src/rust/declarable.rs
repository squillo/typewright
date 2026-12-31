//! `Declarable`: a type a declaration can hold. Every marker of the typed layer is one, except `TsNull`.
//!
//! TypeScript types a declaration by its initializer: `const n = null;` is `null` alone, and so is every later read of
//! `const n: string | null = null;`, so a guard that narrowed it would leave the rest of its block typed `never`. An
//! array literal is typed by its elements the same way: `[null, null]` is `null[]`. So `Block::constant`, and the first
//! element of `Block::array`, which supplies the array's type, ask for a `Declarable`, and a bare `null` is refused at
//! `cargo check` (the owner's ruling "Where T | null wanted (Recommended)"; `BuildError::NullConstant` and
//! `AllNullArray` are gone). `Init<'s>` is what a state record's object literal gives a field of the type: the field's
//! own value, or, for `P | null`, a `NullableInit`, which also takes a bare `null`, since the record's `const` is
//! annotated.
//!
//! Every `NonNull` marker and every `Nullable<P>` is one; the other markers, which are neither, are listed here one by
//! one. A new marker that is neither is added here. Sealed through `Ty`. Each impl is `do_not_recommend`, so a refusal
//! says why a bare `null` cannot be declared, not which other types can.
//!
//! Revision History
//! - 2026-12-22T04:05:37Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): NEW.
//! - 2026-12-23T04:12:37Z @AI(typewright-v1 0.2.0 Phase C G merged onto C, on the owner's rulings "Spell all (Recommended)" and "Exact spellings (Recommended)"): `every_marker_but_a_bare_null_is_declarable` asserts the spelling C gives a walk (`never`) and a class constructor (`typeof Element`), which had none when the test was written.
//! - 2026-12-30T19:32:29Z @AI(typewright-v1 0.2.0 Phase D step (b), TsRecord NonNull for the web i18n store, on the owner's ruling "Make it NonNull (Recommended)"): `TsRecord`'s own impl is removed: the blanket impl over `NonNull` gives it the same `Init`.

/// A type a declaration can hold: every marker but `TsNull`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` cannot be declared: a bare `null` is never declared, since TypeScript would type the declaration `null` alone",
  label = "not `Declarable`",
  note = "give a bare `null` only where a `T | null` is wanted: a setter, a `P | null` argument or state field, or an array element after the first; code generic over a type it declares asks `T: Declarable`"
)]
pub trait Declarable: crate::rust::ty::Ty + std::marker::Sized {
  /// What a state record's object literal gives a field of this type: an `Ex<'s, Self>`, or, for `P | null`, a
  /// `NullableInit<'s, P>`, made by `into()` from a `P | null` or a bare `null`.
  type Init<'s>: crate::rust::given::Given<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::non_null::NonNull> Declarable for T {
  type Init<'s> = crate::rust::ex::Ex<'s, T>;
}

#[diagnostic::do_not_recommend]
impl<P: crate::rust::non_null::NonNull> Declarable for crate::rust::nullable::Nullable<P> {
  type Init<'s> = crate::rust::nullable_init::NullableInit<'s, P>;
}

#[diagnostic::do_not_recommend]
impl<P: crate::rust::non_null::NonNull> Declarable for crate::rust::or_undefined::OrUndefined<P> {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl Declarable for crate::rust::unknown::Unknown {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl Declarable for crate::rust::json_value::JsonValue {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl Declarable for crate::rust::json_number::JsonNumber {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl Declarable for crate::rust::ts_void::TsVoid {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl Declarable for crate::rust::timeout_id::TimeoutId {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl Declarable for crate::rust::interval_id::IntervalId {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl Declarable for crate::rust::in_walk::InWalk {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ty::Ty> Declarable for crate::rust::ts_map::TsMap<T> {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ty::Ty> Declarable for crate::rust::ts_set::TsSet<T> {
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[cfg(feature = "dom-core")]
#[diagnostic::do_not_recommend]
impl<C: crate::rust::instance_class::InstanceClass> Declarable
  for crate::rust::class_of::ClassOf<C>
{
  type Init<'s> = crate::rust::ex::Ex<'s, Self>;
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_marker_but_a_bare_null_is_declarable() {
    // Test: a non-null marker, a nullable, an optional, `unknown`, JSON data, `void`, the two timer ids, a walk (`never`), a
    // record, a map, a set and a class constructor (`typeof Element`) each satisfy the bound, and each declares under its
    // own spelling.
    // Justification: `constant` and `array` ask for the bound, so a marker left out of it would stop compiling where
    // it compiled before the bound existed; a bare `null`'s absence is pinned by
    // `tests/ui/typed/constant_of_a_bare_null.rs`.
    fn spelled<T: super::Declarable>()
    -> std::option::Option<crate::domain::ts_module::types::TsType> {
      T::ts_type()
    }
    type N = crate::rust::ts_number::TsNumber;
    std::assert_eq!(spelled::<N>(), <N as crate::rust::ty::Ty>::ts_type());
    std::assert!(spelled::<crate::rust::nullable::Nullable<N>>().is_some());
    std::assert!(spelled::<crate::rust::or_undefined::OrUndefined<N>>().is_some());
    std::assert!(spelled::<crate::rust::unknown::Unknown>().is_some());
    std::assert!(spelled::<crate::rust::json_value::JsonValue>().is_some());
    std::assert!(spelled::<crate::rust::json_number::JsonNumber>().is_some());
    std::assert!(spelled::<crate::rust::ts_void::TsVoid>().is_some());
    std::assert!(spelled::<crate::rust::timeout_id::TimeoutId>().is_some());
    std::assert!(spelled::<crate::rust::interval_id::IntervalId>().is_some());
    std::assert_eq!(
      spelled::<crate::rust::in_walk::InWalk>(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Never)
    );
    std::assert!(spelled::<crate::rust::ts_record::TsRecord<N>>().is_some());
    std::assert!(spelled::<crate::rust::ts_map::TsMap<N>>().is_some());
    std::assert!(spelled::<crate::rust::ts_set::TsSet<N>>().is_some());
    #[cfg(feature = "dom-core")]
    std::assert_eq!(
      spelled::<crate::rust::class_of::ClassOf<crate::rust::element::Element>>(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::TypeofClass(
        <crate::rust::element::Element as crate::rust::instance_class::InstanceClass>::interface()
      ))
    );
  }
}

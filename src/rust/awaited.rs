//! The result of promise resolution for the types the async builders accept.
//!
//! Revision History
//! - 2026-11-28T22:15:43Z @AI(PRD-875-EXT TW-11 typed async, on Scott's ruling "Expression body when it can"): NEW.

/// The value after JavaScript recursively adopts promises. The marker set is sealed by `Ty`.
pub trait Awaited: crate::rust::ty::Ty {
  /// The value delivered on fulfilment.
  type Value: crate::rust::ty::Ty;
}

impl Awaited for crate::rust::ts_void::TsVoid {
  type Value = Self;
}

impl Awaited for crate::rust::ts_number::TsNumber {
  type Value = Self;
}

impl Awaited for crate::rust::ts_string::TsString {
  type Value = Self;
}

impl Awaited for crate::rust::ts_boolean::TsBoolean {
  type Value = Self;
}

impl Awaited for crate::rust::unknown::Unknown {
  type Value = Self;
}

impl<T: crate::rust::ty::Ty> Awaited for crate::rust::ts_array::TsArray<T> {
  type Value = Self;
}

impl<T: crate::rust::ty::Ty> Awaited for crate::rust::ts_readonly_array::TsReadonlyArray<T> {
  type Value = Self;
}

// The DOM classes in the vendored declaration have no callable `then`.
impl<T: crate::rust::instance_class::InstanceClass> Awaited for T {
  type Value = Self;
}

impl<T: Awaited> Awaited for crate::rust::promise::Promise<T> {
  type Value = T::Value;
}

impl<T: crate::rust::ty::Ty> Awaited for crate::rust::ts_map::TsMap<T> {
  type Value = Self;
}

impl<T: crate::rust::non_null::NonNull + Awaited> Awaited for crate::rust::nullable::Nullable<T>
where
  T::Value: crate::rust::non_null::NonNull,
{
  type Value = crate::rust::nullable::Nullable<T::Value>;
}

impl<T: crate::rust::non_null::NonNull + Awaited> Awaited
  for crate::rust::or_undefined::OrUndefined<T>
where
  T::Value: crate::rust::non_null::NonNull,
{
  type Value = crate::rust::or_undefined::OrUndefined<T::Value>;
}

#[cfg(test)]
mod tests {
  #[test]
  fn resolution_unwraps_promises_and_preserves_containers() {
    // Test: check the associated Rust type before and after resolving nested promises.
    // Justification: returning a promise adopts it recursively, while arrays retain their promised elements.
    fn equals<T: super::Awaited, U: crate::rust::ty::Ty>() -> bool {
      std::any::TypeId::of::<T::Value>() == std::any::TypeId::of::<U>()
    }
    type N = crate::rust::ts_number::TsNumber;
    type P = crate::rust::promise::Promise<N>;
    type A = crate::rust::ts_array::TsArray<P>;
    type Readonly = crate::rust::ts_readonly_array::TsReadonlyArray<P>;
    type Map = crate::rust::ts_map::TsMap<P>;
    type V = crate::rust::ts_void::TsVoid;
    type B = crate::rust::ts_boolean::TsBoolean;
    type S = crate::rust::ts_string::TsString;
    type U = crate::rust::unknown::Unknown;
    type E = crate::rust::element::Element;
    std::assert!(equals::<V, V>());
    std::assert!(equals::<B, B>());
    std::assert!(equals::<S, S>());
    std::assert!(equals::<U, U>());
    std::assert!(equals::<E, E>());
    std::assert!(equals::<crate::rust::promise::Promise<P>, N>());
    std::assert!(equals::<A, A>());
    std::assert!(equals::<Readonly, Readonly>());
    std::assert!(equals::<Map, Map>());
    std::assert!(equals::<
      crate::rust::nullable::Nullable<P>,
      crate::rust::nullable::Nullable<N>,
    >());
    std::assert!(equals::<
      crate::rust::or_undefined::OrUndefined<P>,
      crate::rust::or_undefined::OrUndefined<N>,
    >());
  }
}

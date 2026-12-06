//! Values which cannot supply a callable `then` property in a string-keyed record.
//!
//! Revision History
//! - 2026-11-29T17:50:33Z @AI(typewright-v1 typed fixes, on the owner's ruling "Settled payloads only (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A record with these entry values cannot store a function under the key `then`.
pub(crate) trait NonCallable: crate::rust::ty::Ty {}

impl NonCallable for crate::rust::ts_void::TsVoid {}
impl NonCallable for crate::rust::ts_boolean::TsBoolean {}
impl NonCallable for crate::rust::ts_number::TsNumber {}
impl NonCallable for crate::rust::ts_string::TsString {}
impl<T: crate::rust::instance_class::InstanceClass> NonCallable for T {}
impl<T: crate::rust::ty::Ty> NonCallable for crate::rust::promise::Promise<T> {}
impl<T: crate::rust::ty::Ty> NonCallable for crate::rust::ts_array::TsArray<T> {}
impl<T: crate::rust::ty::Ty> NonCallable for crate::rust::ts_readonly_array::TsReadonlyArray<T> {}
impl<T: crate::rust::ty::Ty> NonCallable for crate::rust::ts_map::TsMap<T> {}
impl<T: crate::rust::ty::Ty> NonCallable for crate::rust::ts_record::TsRecord<T> {}
impl<T: crate::rust::non_null::NonNull + NonCallable> NonCallable
  for crate::rust::nullable::Nullable<T>
{
}
impl<T: crate::rust::non_null::NonNull + NonCallable> NonCallable
  for crate::rust::or_undefined::OrUndefined<T>
{
}

#[cfg(feature = "dom-core")]
impl<T: crate::rust::non_null::NonNull + NonCallable> NonCallable
  for crate::rust::value_or_array::ValueOrArray<T>
{
}

#[cfg(feature = "dom-core")]
impl<T: crate::rust::boolean_dictionary::BooleanDictionary> NonCallable
  for crate::rust::value_or_boolean::ValueOrBoolean<T>
{
}

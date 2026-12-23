//! `Given<'s, T>`: a value given where a `T` is wanted: a value of exactly `T`, or a bare `null` where `T` is
//! `P | null`.
//!
//! It is the rule of the positions that take a bare `null` besides the generated members (the owner's rulings "Where
//! T | null wanted (Recommended)", "Convert all (Recommended)" and "Convert all, re-pin (Recommended)"): an element
//! of `Block::array` after the first, each argument of `call1` to `call5`, the alternate of `choose`, the operand of
//! `strict_eq` and `strict_ne`, each value of `Block::record` and `Block::record_with`, and the value that
//! `Block::set_field`, `Block::set_slot`, `Block::set_key`, an array's `push` or a map's `set` writes. A value of
//! another type is refused as `Ex` alone refused it, and a bare `null` passes only where the wanted type is a
//! `Nullable<P>`. None of those positions types itself: the array's first element, `choose`'s consequent and the
//! comparison's receiver are an exact `Ex<'s, T>`, a call's parameters are its function's, a write's are its
//! field's, slot's, key's, array's or map's, and a record's `T` is its base's or is named when no value but a bare
//! `null` gives it, so a bare `null` never decides the type of what it is part of. A state record's `P | null` field is given its `NullableInit`, which
//! is one too.
//!
//! Sealed: its supertrait, `GivenParts`, is in a crate-private module, so only `Ex`, a declared name's `Var`, a
//! bare `null` and `NullableInit` are given. The `'s` is the script's brand, so a value of another script is not given.
//!
//! Revision History
//! - 2026-12-22T04:05:37Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): NEW.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): docs only: the positions that take a `Given` now include each argument of `call1` to `call5` and the value `set_field`, `set_slot`, `set_key`, `push` and a map's `set` write.
//! - 2026-12-22T19:19:41Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all, re-pin (Recommended)"): docs only: the positions that take a `Given` now include the operand of `strict_eq` and `strict_ne` and each value of `record` and `record_with`.

/// A value given where a `T` is wanted: a value of `T`, or a bare `null` where `T` is `P | null`.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not given where a `{T}` is wanted",
  label = "not a `{T}`",
  note = "a value is given where its own type is wanted, and a bare `null` only where a `P | null` is"
)]
pub trait Given<'s, T: crate::rust::ty::Ty>: crate::rust::given_parts::GivenParts {}

impl<'s, T: crate::rust::ty::Ty> Given<'s, T> for crate::rust::ex::Ex<'s, T> {}

impl<'s, T: crate::rust::ty::Ty> Given<'s, T> for crate::rust::var::Var<'s, T> {}

impl<'s, P: crate::rust::non_null::NonNull> Given<'s, crate::rust::nullable::Nullable<P>>
  for crate::rust::ex::Ex<'s, crate::rust::ts_null::TsNull>
{
}

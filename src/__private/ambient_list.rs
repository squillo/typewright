//! `AmbientList`: a list of types, each `Ambient`, and the reach of all of them joined.
//!
//! `state_record!` writes a record's field types, and `module_contract!` its exports' signatures, as a list of nested
//! pairs ending in `()` (`(A, (B, ()))`), and implements `AmbientFields` or `AmbientExports` with the list's reach. A
//! list holding a type that is not `Ambient` (a decoded record, or what holds one) is not an `AmbientList`, so the
//! record or the contract is not `Ambient` either.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "Carry via macros (Recommended)"): NEW.

/// A list of `Ambient` types: `()`, or a pair of an `Ambient` type and a list.
pub trait AmbientList {
  /// The reach of every type of the list joined: `Everywhere` for the empty list.
  type Reach: crate::rust::reach::Reach;
}

impl AmbientList for () {
  type Reach = crate::rust::everywhere::Everywhere;
}

impl<H: crate::rust::ambient::Ambient, T: AmbientList> AmbientList for (H, T) {
  type Reach = <H::Reach as crate::rust::reach::Reach>::Join<T::Reach>;
}

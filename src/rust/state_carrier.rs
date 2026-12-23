//! `StateCarrier`: what the fields of a `state_record!` struct hold, for one use of the struct.
//!
//! `state_record!` writes one struct, generic over its carrier: with `StateMark` (the default) it is the record's
//! declaration, the name `State<S>` takes; with `StateValue<'s>` each field is what the object literal gives it
//! (`Block::state`), the field type's `Declarable::Init`: its `Ex`, or for a `P | null` field a `NullableInit`, which a
//! bare `null` makes too; with `StatePlaces<'s>` each field is the `StateField` that reads and writes it
//! (`Ex<State<S>>::places`). One struct for the three keeps the field set closed: a field the literal leaves out, a
//! field the record does not have and a value of another type are each a Rust error in the literal.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-22T04:03:59Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): a field's marker is `Declarable` (every marker but a bare `null`'s), so `StateValue` can give a `P | null` field its `NullableInit`.

/// What a state record's fields hold.
pub trait StateCarrier {
  /// What a field of marker `F` holds.
  type Of<F: crate::rust::declarable::Declarable>;
}

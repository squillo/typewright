//! `StatePlaces<'s>`: the carrier of a state record's field handles, each the place one field is read and written at.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-22T04:03:59Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the carrier's bound is `Declarable`, as `StateCarrier`'s is now; nothing else changed.

/// The carrier of a state record's field handles: each field is a `StateField`.
#[derive(Debug)]
pub struct StatePlaces<'s>(std::marker::PhantomData<fn(&'s ()) -> &'s ()>);

impl<'s> crate::rust::state_carrier::StateCarrier for StatePlaces<'s> {
  type Of<F: crate::rust::declarable::Declarable> = crate::rust::state_field::StateField<'s, F>;
}

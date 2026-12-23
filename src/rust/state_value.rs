//! `StateValue<'s>`: the carrier of a state record's object literal, whose fields hold the values it is built from:
//! each field's `Declarable::Init`, the field's `Ex`, or for a `P | null` field a `NullableInit` (`b.null().into()`
//! or `value.or_null().into()`).
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-22T04:03:59Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): a field holds its marker's `Declarable::Init<'s>`, its `Ex` as before for every marker but `P | null`, whose field holds a `NullableInit`, so the literal can give it a bare `null`.

/// The carrier of a state record's object literal: each field is its value, its marker's `Declarable::Init`.
#[derive(Debug)]
pub struct StateValue<'s>(std::marker::PhantomData<fn(&'s ()) -> &'s ()>);

impl<'s> crate::rust::state_carrier::StateCarrier for StateValue<'s> {
  type Of<F: crate::rust::declarable::Declarable> =
    <F as crate::rust::declarable::Declarable>::Init<'s>;
}

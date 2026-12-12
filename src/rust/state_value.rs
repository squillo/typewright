//! `StateValue<'s>`: the carrier of a state record's object literal, whose fields hold the values it is built from.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

/// The carrier of a state record's object literal: each field is the `Ex` of its value.
#[derive(Debug)]
pub struct StateValue<'s>(std::marker::PhantomData<fn(&'s ()) -> &'s ()>);

impl<'s> crate::rust::state_carrier::StateCarrier for StateValue<'s> {
  type Of<F: crate::rust::ty::Ty> = crate::rust::ex::Ex<'s, F>;
}

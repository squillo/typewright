//! `StateMark`: the carrier of a state record's declaration, whose fields hold nothing.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-22T04:03:59Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the carrier's bound is `Declarable`, as `StateCarrier`'s is now; nothing else changed.

/// The carrier of a state record's declaration: `Session` alone is `Session<StateMark>`, the name `State<Session>`
/// takes.
#[derive(Debug)]
pub enum StateMark {}

impl crate::rust::state_carrier::StateCarrier for StateMark {
  type Of<F: crate::rust::declarable::Declarable> = std::marker::PhantomData<fn() -> F>;
}

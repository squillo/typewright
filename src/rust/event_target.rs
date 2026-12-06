//! `EventTarget`: the DOM's base interface for anything that receives events.
//!
//! The ancestor of `Element` and `Document`, and the type of an event's `target` (as `EventTarget |
//! null`). `ts_type` is `None`: the model's `DomInterface` has no `EventTarget`, and a parameter of
//! this type is refused as `Unannotatable` until it does.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The DOM's `EventTarget`.
#[derive(Debug)]
pub enum EventTarget {}

impl crate::rust::seal::Seal for EventTarget {}

impl crate::rust::ty::Ty for EventTarget {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::rust::non_null::NonNull for EventTarget {}

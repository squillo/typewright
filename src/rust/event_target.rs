//! `EventTarget`: the DOM's base interface for anything that receives events.
//!
//! The ancestor of `Element` and `Document`, and the type of an event's `target` (as `EventTarget |
//! null`). `ts_type` is `None`: the model's `DomInterface` has no `EventTarget`, and a parameter of
//! this type is refused as `Unannotatable` until it does.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).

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

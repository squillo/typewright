//! `EventTarget`: the DOM's base interface for anything that receives events.
//!
//! The ancestor of `Element` and `Document`, and the type of an event's `target` (as `EventTarget |
//! null`). `ts_type` is `None`: the model's `DomInterface` has no `EventTarget`, and a parameter of
//! this type is refused as `Unannotatable` until it does.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// The DOM's `EventTarget`.
#[derive(Debug)]
pub enum EventTarget {}

impl crate::domain::typed::seal::Seal for EventTarget {}

impl crate::domain::typed::ty::Ty for EventTarget {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::domain::typed::non_null::NonNull for EventTarget {}

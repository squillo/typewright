//! `EventTarget`: the DOM's base interface for anything that receives events.
//!
//! The ancestor of `Element` and `Document`, and the type of an event's `target` (as `EventTarget |
//! null`). It is spelled `EventTarget`, the generated lib class `DomInterface::Lib(LibClass::EventTarget)` (the owner's
//! ruling "Spell all (Recommended)"), so a parameter or a constant of it is annotated.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled `EventTarget` through the generated lib class `LibClass::EventTarget`, so `Unannotatable` is gone for it; the doc says so; a test, appended last.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// The DOM's `EventTarget`.
#[derive(Debug)]
pub enum EventTarget {}

impl crate::rust::seal::Seal for EventTarget {}

impl crate::rust::ty::Ty for EventTarget {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Lib(
          crate::domain::ts_module::lib_class::LibClass::EventTarget,
        ),
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for EventTarget {}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for EventTarget {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_is_spelled_by_its_lib_class() {
    // Test: the marker is spelled `DomInterface::Lib(LibClass::EventTarget)`, which prints `EventTarget`.
    // Justification: the model already holds lib.dom's `EventTarget` as a class name, so the marker is annotated by the
    // one table its class read prints from; any other spelling would name another type.
    std::assert_eq!(
      <super::EventTarget as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Lib(
          crate::domain::ts_module::lib_class::LibClass::EventTarget,
        ),
      ))
    );
    std::assert_eq!(
      crate::domain::ts_module::dom_interface::DomInterface::Lib(
        crate::domain::ts_module::lib_class::LibClass::EventTarget,
      )
      .text(),
      "EventTarget"
    );
  }
}

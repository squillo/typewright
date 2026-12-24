//! `MouseEvent`: the DOM's mouse event, a subtype of `Event`, and its members.
//!
//! The members are flattened onto this type (the DOM's inheritance is not Rust's), so `target` is
//! offered here as well as on `Event`. `button` is a number; the four modifier flags are booleans.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `target`, `button` and the four modifier
//!   flags.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`, and `InstanceClass::interface` in place of `class_read`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `DomOnly`, since lib.webworker.d.ts does not declare it, so a foreign global of it can be declared only for a place with the DOM.

/// The DOM's `MouseEvent`.
#[derive(Debug)]
pub enum MouseEvent {}

impl crate::rust::seal::Seal for MouseEvent {}

impl crate::rust::ty::Ty for MouseEvent {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::MouseEvent,
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for MouseEvent {}

impl crate::rust::extends::Extends<crate::rust::event::Event> for MouseEvent {}

impl crate::rust::instance_class::InstanceClass for MouseEvent {
  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface {
    crate::domain::ts_module::dom_interface::DomInterface::MouseEvent
  }
}

impl<'s> crate::rust::ex::Ex<'s, MouseEvent> {
  /// `self.target` (inherited from `Event`).
  pub fn target(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::event_target::EventTarget>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("target")
  }

  /// `self.button`.
  pub fn button(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("button")
  }

  /// `self.metaKey`.
  pub fn meta_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("metaKey")
  }

  /// `self.ctrlKey`.
  pub fn ctrl_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("ctrlKey")
  }

  /// `self.shiftKey`.
  pub fn shift_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("shiftKey")
  }

  /// `self.altKey`.
  pub fn alt_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("altKey")
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for MouseEvent {
  type Reach = crate::rust::dom_only::DomOnly;
}

#[cfg(test)]
mod tests {
  #[test]
  fn mouse_event_spells_the_dom_mouse_event() {
    // Test: the marker's spelling names the model's `MouseEvent`.
    // Justification: a listener's parameter annotation is derived from here.
    std::assert_eq!(
      <super::MouseEvent as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::MouseEvent
      ))
    );
  }
}

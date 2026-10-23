//! `MouseEvent`: the DOM's mouse event, a subtype of `Event`, and its members.
//!
//! The members are flattened onto this type (the DOM's inheritance is not Rust's), so `target` is
//! offered here as well as on `Event`. `button` is a number; the four modifier flags are booleans.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `target`, `button` and the four modifier
//!   flags.

/// The DOM's `MouseEvent`.
#[derive(Debug)]
pub enum MouseEvent {}

impl crate::domain::typed::seal::Seal for MouseEvent {}

impl crate::domain::typed::ty::Ty for MouseEvent {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::MouseEvent,
    ))
  }
}

impl crate::domain::typed::non_null::NonNull for MouseEvent {}

impl crate::domain::typed::extends::Extends<crate::domain::typed::event::Event> for MouseEvent {}

impl crate::domain::typed::instance_class::InstanceClass for MouseEvent {
  fn class_read() -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::dom_class(
      crate::domain::ts_module::dom_interface::DomInterface::MouseEvent,
    )
  }
}

impl<'s> crate::domain::typed::ex::Ex<'s, MouseEvent> {
  /// `self.target` (inherited from `Event`).
  pub fn target(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::nullable::Nullable<crate::domain::typed::event_target::EventTarget>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("target")
  }

  /// `self.button`.
  pub fn button(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("button")
  }

  /// `self.metaKey`.
  pub fn meta_key(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("metaKey")
  }

  /// `self.ctrlKey`.
  pub fn ctrl_key(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("ctrlKey")
  }

  /// `self.shiftKey`.
  pub fn shift_key(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("shiftKey")
  }

  /// `self.altKey`.
  pub fn alt_key(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("altKey")
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn mouse_event_spells_the_dom_mouse_event() {
    // Test: the marker's spelling names the model's `MouseEvent`.
    // Justification: a listener's parameter annotation is derived from here.
    std::assert_eq!(
      <super::MouseEvent as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::MouseEvent
      ))
    );
  }
}

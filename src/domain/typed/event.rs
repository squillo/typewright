//! `Event`: the DOM's base event, and its members.
//!
//! `target` is `EventTarget | null`, exactly as the DOM library types it, so using it as an element
//! needs a guard (`Block::guard_instance_of`) that the type checker follows. The member set is the
//! allowlisted surface a first script needs; the generated declarations (TW-7) replace the hand
//! list.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `target`.

/// The DOM's `Event`.
#[derive(Debug)]
pub enum Event {}

impl crate::domain::typed::seal::Seal for Event {}

impl crate::domain::typed::ty::Ty for Event {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::Event,
    ))
  }
}

impl crate::domain::typed::non_null::NonNull for Event {}

impl crate::domain::typed::instance_class::InstanceClass for Event {
  fn class_read() -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::dom_class(
      crate::domain::ts_module::dom_interface::DomInterface::Event,
    )
  }
}

impl<'s> crate::domain::typed::ex::Ex<'s, Event> {
  /// `self.target`.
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
}

#[cfg(test)]
mod tests {
  #[test]
  fn event_spells_the_dom_event_and_reads_its_class() {
    // Test: the marker's spelling and class read name the model's `Event`.
    // Justification: the annotation and the `instanceof` right side come from the one table.
    std::assert_eq!(
      <super::Event as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Event
      ))
    );
    std::assert_eq!(
      <super::Event as crate::domain::typed::instance_class::InstanceClass>::class_read(),
      crate::domain::ts_module::expr::Expr::dom_class(
        crate::domain::ts_module::dom_interface::DomInterface::Event
      )
    );
  }
}

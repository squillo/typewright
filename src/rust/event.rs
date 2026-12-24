//! `Event`: the DOM's base event, and its members.
//!
//! `target` is `EventTarget | null`, exactly as the DOM library types it, so using it as an element
//! needs a guard (`Block::guard_instance_of`) that the type checker follows. The member set is the
//! allowlisted surface a first script needs; the generated declarations (TW-7) replace the hand
//! list.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `target`.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`, and `InstanceClass::interface` in place of `class_read`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// The DOM's `Event`.
#[derive(Debug)]
pub enum Event {}

impl crate::rust::seal::Seal for Event {}

impl crate::rust::ty::Ty for Event {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Event,
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for Event {}

impl crate::rust::instance_class::InstanceClass for Event {
  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface {
    crate::domain::ts_module::dom_interface::DomInterface::Event
  }
}

impl<'s> crate::rust::ex::Ex<'s, Event> {
  /// `self.target`.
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
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for Event {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn event_spells_the_dom_event_and_reads_its_class() {
    // Test: the marker's spelling and class read name the model's `Event`.
    // Justification: the annotation and the `instanceof` right side come from the one table.
    std::assert_eq!(
      <super::Event as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Event
      ))
    );
    std::assert_eq!(
      <super::Event as crate::rust::instance_class::InstanceClass>::class_read(),
      crate::domain::ts_module::expr::Expr::dom_class(
        crate::domain::ts_module::dom_interface::DomInterface::Event
      )
    );
  }
}

//! `Element`: the DOM's element, a subtype of `EventTarget`, and its members.
//!
//! `closest` and `getAttribute` are offered in their plain string forms only. The DOM library's
//! generic overloads (`closest<E extends Element>(...)`) are deliberately NOT modelled: a type
//! argument the caller supplies and the library trusts without checking is exactly the unsound
//! escape the typed layer exists to remove.
//!
//! The members are generic over `Extends<Element>`, so every subtype of `Element` (an `HTMLElement`, an
//! `HTMLVideoElement`) has them without a copy on each subtype: the DOM's inheritance, as Rust's.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `closest` and `getAttribute`.
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): the members are generic over `Extends<Element>` (a
//!   narrowed `HTMLVideoElement` needs `closest`), and `contains` is added.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`, and `InstanceClass::interface` in place of `class_read`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `DomOnly`, since lib.webworker.d.ts does not declare it, so a foreign global of it can be declared only for a place with the DOM.

/// The DOM's `Element`.
#[derive(Debug)]
pub enum Element {}

impl crate::rust::seal::Seal for Element {}

impl crate::rust::ty::Ty for Element {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Element,
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for Element {}

impl crate::rust::extends::Extends<crate::rust::event_target::EventTarget> for Element {}

impl crate::rust::instance_class::InstanceClass for Element {
  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface {
    crate::domain::ts_module::dom_interface::DomInterface::Element
  }
}

impl<'s, I: crate::rust::extends::Extends<Element>> crate::rust::ex::Ex<'s, I> {
  /// `self.closest(selector)`.
  pub fn closest(
    &self,
    selector: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<Element>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "closest",
      std::vec![selector.expr().clone()],
      selector.refs(),
    )
  }

  /// `self.getAttribute(name)`.
  pub fn get_attribute(
    &self,
    name: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("getAttribute", std::vec![name.expr().clone()], name.refs())
  }

  /// `self.contains(other)`: whether `other` is `self` or inside it.
  pub fn contains(
    &self,
    other: &crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<Element>>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("contains", std::vec![other.expr().clone()], other.refs())
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for Element {
  type Reach = crate::rust::dom_only::DomOnly;
}

#[cfg(test)]
mod tests {
  #[test]
  fn element_spells_the_dom_element_and_reads_its_class() {
    // Test: the marker's spelling and class read name the model's `Element`.
    // Justification: the annotation and the `instanceof` right side come from the one table.
    std::assert_eq!(
      <super::Element as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Element
      ))
    );
    std::assert_eq!(
      <super::Element as crate::rust::instance_class::InstanceClass>::class_read(),
      crate::domain::ts_module::expr::Expr::dom_class(
        crate::domain::ts_module::dom_interface::DomInterface::Element
      )
    );
  }
}

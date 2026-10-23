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
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `closest` and `getAttribute`.
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): the members are generic over `Extends<Element>` (a
//!   narrowed `HTMLVideoElement` needs `closest`), and `contains` is added.

/// The DOM's `Element`.
#[derive(Debug)]
pub enum Element {}

impl crate::domain::typed::seal::Seal for Element {}

impl crate::domain::typed::ty::Ty for Element {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::Element,
    ))
  }
}

impl crate::domain::typed::non_null::NonNull for Element {}

impl crate::domain::typed::extends::Extends<crate::domain::typed::event_target::EventTarget>
  for Element
{
}

impl crate::domain::typed::instance_class::InstanceClass for Element {
  fn class_read() -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::dom_class(
      crate::domain::ts_module::dom_interface::DomInterface::Element,
    )
  }
}

impl<'s, I: crate::domain::typed::extends::Extends<Element>> crate::domain::typed::ex::Ex<'s, I> {
  /// `self.closest(selector)`.
  pub fn closest(
    &self,
    selector: &crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_string::TsString>,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::nullable::Nullable<Element>>,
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
    name: &crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_string::TsString>,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::nullable::Nullable<crate::domain::typed::ts_string::TsString>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method("getAttribute", std::vec![name.expr().clone()], name.refs())
  }

  /// `self.contains(other)`: whether `other` is `self` or inside it.
  pub fn contains(
    &self,
    other: &crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::nullable::Nullable<Element>,
    >,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("contains", std::vec![other.expr().clone()], other.refs())
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn element_spells_the_dom_element_and_reads_its_class() {
    // Test: the marker's spelling and class read name the model's `Element`.
    // Justification: the annotation and the `instanceof` right side come from the one table.
    std::assert_eq!(
      <super::Element as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Element
      ))
    );
    std::assert_eq!(
      <super::Element as crate::domain::typed::instance_class::InstanceClass>::class_read(),
      crate::domain::ts_module::expr::Expr::dom_class(
        crate::domain::ts_module::dom_interface::DomInterface::Element
      )
    );
  }
}

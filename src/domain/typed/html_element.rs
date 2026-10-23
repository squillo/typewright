//! `HtmlElement`: the DOM's `HTMLElement`, a subtype of `Element`, and its members.
//!
//! `focus` is offered to every subtype of `HTMLElement` (an `HTMLVideoElement` is one), not only to the
//! type itself: the member impl is generic over `Extends<HtmlElement>`, which is how the DOM's
//! inheritance becomes Rust's without copying a member onto each subtype.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW. `focus`, for the `ended` listener's focus return.

/// The DOM's `HTMLElement`.
#[derive(Debug)]
pub enum HtmlElement {}

impl crate::domain::typed::seal::Seal for HtmlElement {}

impl crate::domain::typed::ty::Ty for HtmlElement {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::HtmlElement,
    ))
  }
}

impl crate::domain::typed::non_null::NonNull for HtmlElement {}

impl crate::domain::typed::extends::Extends<crate::domain::typed::element::Element>
  for HtmlElement
{
}

impl crate::domain::typed::extends::Extends<crate::domain::typed::event_target::EventTarget>
  for HtmlElement
{
}

impl crate::domain::typed::instance_class::InstanceClass for HtmlElement {
  fn class_read() -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::dom_class(
      crate::domain::ts_module::dom_interface::DomInterface::HtmlElement,
    )
  }
}

impl<'s, I: crate::domain::typed::extends::Extends<HtmlElement>>
  crate::domain::typed::ex::Ex<'s, I>
{
  /// `self.focus()`.
  pub fn focus(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("focus", std::vec::Vec::new(), &[])
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn html_element_spells_the_dom_html_element_and_reads_its_class() {
    // Test: the marker's spelling and class read name the model's `HtmlElement`.
    // Justification: the annotation and the `instanceof` right side come from the one table.
    std::assert_eq!(
      <super::HtmlElement as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlElement
      ))
    );
    std::assert_eq!(
      <super::HtmlElement as crate::domain::typed::instance_class::InstanceClass>::class_read(),
      crate::domain::ts_module::expr::Expr::dom_class(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlElement
      )
    );
  }
}

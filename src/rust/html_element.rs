//! `HtmlElement`: the DOM's `HTMLElement`, a subtype of `Element`, and its members.
//!
//! `focus` is offered to every subtype of `HTMLElement` (an `HTMLVideoElement` is one), not only to the
//! type itself: the member impl is generic over `Extends<HtmlElement>`, which is how the DOM's
//! inheritance becomes Rust's without copying a member onto each subtype.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): NEW. `focus`, for the `ended` listener's focus return.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`, and `InstanceClass::interface` in place of `class_read`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `DomOnly`, since lib.webworker.d.ts does not declare it, so a foreign global of it can be declared only for a place with the DOM.

/// The DOM's `HTMLElement`.
#[derive(Debug)]
pub enum HtmlElement {}

impl crate::rust::seal::Seal for HtmlElement {}

impl crate::rust::ty::Ty for HtmlElement {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlElement,
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for HtmlElement {}

impl crate::rust::extends::Extends<crate::rust::element::Element> for HtmlElement {}

impl crate::rust::extends::Extends<crate::rust::event_target::EventTarget> for HtmlElement {}

impl crate::rust::instance_class::InstanceClass for HtmlElement {
  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface {
    crate::domain::ts_module::dom_interface::DomInterface::HtmlElement
  }
}

impl<'s, I: crate::rust::extends::Extends<HtmlElement>> crate::rust::ex::Ex<'s, I> {
  /// `self.focus()`.
  pub fn focus(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("focus", std::vec::Vec::new(), &[])
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for HtmlElement {
  type Reach = crate::rust::dom_only::DomOnly;
}

#[cfg(test)]
mod tests {
  #[test]
  fn html_element_spells_the_dom_html_element_and_reads_its_class() {
    // Test: the marker's spelling and class read name the model's `HtmlElement`.
    // Justification: the annotation and the `instanceof` right side come from the one table.
    std::assert_eq!(
      <super::HtmlElement as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlElement
      ))
    );
    std::assert_eq!(
      <super::HtmlElement as crate::rust::instance_class::InstanceClass>::class_read(),
      crate::domain::ts_module::expr::Expr::dom_class(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlElement
      )
    );
  }
}

//! `NodeInterface`: a DOM interface that is a `Node`, the one kind of type a `NodeListOf<T>` may hold.
//!
//! TypeScript declares `NodeListOf<TNode extends Node>`, so `NodeListOf<Event>` is a type error. This type
//! is built only by `NodeInterface::new`, which asks `DomInterface::is_node` and refuses an interface that is
//! not a node (`PrintError::NotANode`), so `TsType::NodeListOf` cannot be built around one. `is_node` is an
//! exhaustive match, so a DOM interface added later is classified before the crate compiles.
//!
//! Revision History
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A DOM interface that is a `Node`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeInterface {
  /// The interface, already checked to be a node.
  interface: crate::domain::ts_module::dom_interface::DomInterface,
}

impl NodeInterface {
  /// `interface` as a node interface, or `PrintError::NotANode` when it is not a node.
  ///
  /// ```
  /// let element = typewright::domain::ts_module::node_interface::NodeInterface::new(
  ///   typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement,
  /// );
  /// std::assert!(element.is_ok());
  /// let event = typewright::domain::ts_module::node_interface::NodeInterface::new(
  ///   typewright::domain::ts_module::dom_interface::DomInterface::Event,
  /// );
  /// std::assert!(event.is_err());
  /// ```
  pub fn new(
    interface: crate::domain::ts_module::dom_interface::DomInterface,
  ) -> std::result::Result<NodeInterface, crate::error::print_error::PrintError> {
    match crate::domain::ts_module::dom_interface::DomInterface::is_node(interface) {
      true => std::result::Result::Ok(NodeInterface { interface }),
      false => {
        std::result::Result::Err(crate::error::print_error::PrintError::NotANode { interface })
      }
    }
  }

  /// The interface.
  pub fn interface(self) -> crate::domain::ts_module::dom_interface::DomInterface {
    self.interface
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_element_interface_is_built_and_every_other_is_refused() {
    // Test: the six element interfaces are built and keep their interface; `Event`, `MouseEvent`,
    // `KeyboardEvent` and `Response` are refused with `NotANode` naming them, whose message names the interface.
    // Justification: `NodeListOf<T>` holds only a node, and each element interface is one while the other four are
    // not (DOM: `Element` extends `Node`; an event and a response do not); the list is written out here, not
    // read from `is_node`, so a misclassified interface fails this test.
    type Dom = crate::domain::ts_module::dom_interface::DomInterface;
    for (interface, node) in [
      (Dom::Element, true),
      (Dom::HtmlElement, true),
      (Dom::HtmlVideoElement, true),
      (Dom::Event, false),
      (Dom::MouseEvent, false),
      (Dom::HtmlFormElement, true),
      (Dom::HtmlInputElement, true),
      (Dom::HtmlButtonElement, true),
      (Dom::KeyboardEvent, false),
      (Dom::Response, false),
    ] {
      let built = super::NodeInterface::new(interface);
      match node {
        true => std::assert_eq!(
          built.map(super::NodeInterface::interface),
          std::result::Result::Ok(interface)
        ),
        false => std::assert_eq!(
          built,
          std::result::Result::Err(crate::error::print_error::PrintError::NotANode { interface })
        ),
      }
    }
    let message = crate::error::print_error::PrintError::NotANode {
      interface: Dom::KeyboardEvent,
    }
    .to_string();
    std::assert!(message.contains("`KeyboardEvent`"), "{message}");
  }
}

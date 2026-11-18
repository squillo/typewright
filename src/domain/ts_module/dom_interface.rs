//! `DomInterface`: the closed set of DOM interfaces a generated script names, and their one spelling.
//!
//! One name, two uses, one table. A DOM interface is the TypeScript type of an erasable slot
//! (`types::TsType::Dom`, printed by `type_printer`) and the run-time class an `instanceof` test
//! reads (`expr::Expr::DomClass`, printed by `expr_printer`). Both print `DomInterface::text`, so a
//! type and the class that narrows to it can never be spelled two ways: a misspelt class name would
//! pass `JsIdent` and throw a ReferenceError in the browser. The interface is a MEANING (a host
//! class); its spelling is the DOM's (WHATWG DOM and HTML), shared by the TypeScript and JavaScript
//! projections. The Python printer (W5-HERMES) has no DOM and refuses it.
//!
//! CLOSED: the interfaces the first generated seam needs; a new one is a LAST-POSITION variant
//! (SQUILLO_BOOK ch15 §172). Every spelling is a `JsIdent` (not a reserved word, not a restricted
//! global; a test proves it), so a read of it is a plain global read.
//!
//! Revision History
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): NEW. `DomInterface::{Element,
//!   HtmlElement, HtmlVideoElement, Event, MouseEvent}` and `text`, the one spelling table the type
//!   printer and the `instanceof` class read share.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): five LAST-POSITION variants
//!   the second generated seam names: `HtmlFormElement`, `HtmlInputElement`, `HtmlButtonElement`,
//!   `KeyboardEvent`, and `Response` (WHATWG Fetch's class, a global like the DOM's; the type of
//!   what `fetch` resolves to).
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).
//! - 2026-11-18T02:50:00Z @AI(PRD-875-EXT TW-11 L10): `is_node`, which `NodeInterface` asks.
//! - 2026-11-18T13:04:00Z @AI(PRD-875-EXT TW-11 L10, named types): `ALL`, every interface in declaration order, read by `type_name::TypeName::new`; a test pins it to the test module's own list.

/// A DOM interface a generated script names as a type or reads as a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DomInterface {
  /// `Element` (what `querySelector` and `closest` return when they find something).
  Element,
  /// `HTMLElement`.
  HtmlElement,
  /// `HTMLVideoElement`.
  HtmlVideoElement,
  /// `Event`.
  Event,
  /// `MouseEvent` (what a `click` listener receives).
  MouseEvent,
  /// `HTMLFormElement`.
  HtmlFormElement,
  /// `HTMLInputElement` (what carries a typed `value`).
  HtmlInputElement,
  /// `HTMLButtonElement` (what carries `disabled`).
  HtmlButtonElement,
  /// `KeyboardEvent` (what a `keydown` listener receives).
  KeyboardEvent,
  /// `Response` (what `fetch` resolves to; WHATWG Fetch, a global class like the DOM's).
  Response,
}

impl DomInterface {
  /// Every interface, in declaration order: what `type_name::TypeName::new` reads to refuse a DOM spelling, so a
  /// named type never prints the text of a `TsType::Dom`.
  pub const ALL: [DomInterface; 10] = [
    DomInterface::Element,
    DomInterface::HtmlElement,
    DomInterface::HtmlVideoElement,
    DomInterface::Event,
    DomInterface::MouseEvent,
    DomInterface::HtmlFormElement,
    DomInterface::HtmlInputElement,
    DomInterface::HtmlButtonElement,
    DomInterface::KeyboardEvent,
    DomInterface::Response,
  ];

  /// The interface's DOM spelling: the one text both the type and the class read print.
  ///
  /// ```
  /// std::assert_eq!(
  ///   typewright::domain::ts_module::dom_interface::DomInterface::text(
  ///     typewright::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
  ///   ),
  ///   "HTMLVideoElement"
  /// );
  /// ```
  pub const fn text(self) -> &'static str {
    match self {
      DomInterface::Element => "Element",
      DomInterface::HtmlElement => "HTMLElement",
      DomInterface::HtmlVideoElement => "HTMLVideoElement",
      DomInterface::Event => "Event",
      DomInterface::MouseEvent => "MouseEvent",
      DomInterface::HtmlFormElement => "HTMLFormElement",
      DomInterface::HtmlInputElement => "HTMLInputElement",
      DomInterface::HtmlButtonElement => "HTMLButtonElement",
      DomInterface::KeyboardEvent => "KeyboardEvent",
      DomInterface::Response => "Response",
    }
  }

  /// Whether the interface is a `Node` (an element), the one kind of type a `NodeListOf<T>` may hold
  /// (`node_interface::NodeInterface`). Exhaustive, so an interface added later is classified here first.
  pub const fn is_node(self) -> bool {
    match self {
      DomInterface::Element
      | DomInterface::HtmlElement
      | DomInterface::HtmlVideoElement
      | DomInterface::HtmlFormElement
      | DomInterface::HtmlInputElement
      | DomInterface::HtmlButtonElement => true,
      DomInterface::Event
      | DomInterface::MouseEvent
      | DomInterface::KeyboardEvent
      | DomInterface::Response => false,
    }
  }
}

#[cfg(test)]
mod tests {
  /// Every interface, in declaration order.
  const ALL: [super::DomInterface; 10] = [
    super::DomInterface::Element,
    super::DomInterface::HtmlElement,
    super::DomInterface::HtmlVideoElement,
    super::DomInterface::Event,
    super::DomInterface::MouseEvent,
    super::DomInterface::HtmlFormElement,
    super::DomInterface::HtmlInputElement,
    super::DomInterface::HtmlButtonElement,
    super::DomInterface::KeyboardEvent,
    super::DomInterface::Response,
  ];

  #[test]
  fn every_spelling_is_distinct_and_a_plain_global_read() {
    // Test: no two interfaces share a spelling, and `JsIdent` accepts each one.
    // Justification: the class read prints this text as a name, so it must be a name no reserved
    // word or restricted global rule refuses; two variants with one spelling would break injectivity.
    for (index, interface) in ALL.iter().enumerate() {
      let text = super::DomInterface::text(*interface);
      std::assert!(
        crate::domain::js_literal::js_ident::JsIdent::new(text).is_ok(),
        "{interface:?}"
      );
      for later in &ALL[index + 1..] {
        std::assert_ne!(
          text,
          super::DomInterface::text(*later),
          "{interface:?} and {later:?}"
        );
      }
    }
  }

  #[test]
  fn the_public_list_holds_every_interface_in_declaration_order() {
    // Test: `DomInterface::ALL` equals this module's own list, written out here.
    // Justification: `TypeName::new` refuses a DOM spelling by reading `ALL`, so an interface missing from it
    // could be printed by a named type too, one text for two values.
    std::assert_eq!(super::DomInterface::ALL, ALL);
  }

  #[test]
  fn each_spelling_is_the_dom_name() {
    // Test: the ten spellings, byte for byte.
    // Justification: the QA type verdict and the browser both resolve these exact names; a
    // misspelling is an unknown type in TypeScript and a ReferenceError at run time.
    let spelled: [&str; 10] = [
      "Element",
      "HTMLElement",
      "HTMLVideoElement",
      "Event",
      "MouseEvent",
      "HTMLFormElement",
      "HTMLInputElement",
      "HTMLButtonElement",
      "KeyboardEvent",
      "Response",
    ];
    for (interface, expected) in ALL.iter().zip(spelled.iter()) {
      std::assert_eq!(super::DomInterface::text(*interface), *expected);
    }
  }
}

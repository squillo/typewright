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
//! (the design book ch15 §172). Every spelling is a `JsIdent` (not a reserved word, not a restricted
//! global; a test proves it), so a read of it is a plain global read.
//!
//! Revision History
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): NEW. `DomInterface::{Element,
//!   HtmlElement, HtmlVideoElement, Event, MouseEvent}` and `text`, the one spelling table the type
//!   printer and the `instanceof` class read share.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): five LAST-POSITION variants
//!   the second generated seam names: `HtmlFormElement`, `HtmlInputElement`, `HtmlButtonElement`,
//!   `KeyboardEvent`, and `Response` (WHATWG Fetch's class, a global like the DOM's; the type of
//!   what `fetch` resolves to).
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): `is_node`, which `NodeInterface` asks.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types): `ALL`, every interface in declaration order, read by `type_name::TypeName::new`; a test pins it to the test module's own list.
//! - 2026-11-21T01:11:43Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): `Lib(LibClass)`, appended last: a lib.dom name with a global class, from the generated table, answered in `text` and `is_node` by that table; `ALL` stays the ten hand variants.
//! - 2026-11-25T23:18:07Z @AI(typewright-v1 TW-7 step (e), on the owner's rulings "Admit in_worker names" and "Re-pin both"): `in_worker`, appended last: whether lib.webworker.d.ts declares the interface's class too (`Event` and `Response` of the hand variants; a `Lib` class by its generated table), which the capability audit admits where there is no DOM; dom-gen's agreement check holds the hand answers to the vendored file. A test, appended last.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): classify element interfaces.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  /// Any other lib.dom name with a global class, from the generated `lib_class::LibClass` (the owner's ruling "Two
  /// tables"): a type and the class an `instanceof` reads, like every variant above. A lib name with no class is
  /// `types::TsType::Lib`, never this.
  Lib(crate::domain::ts_module::lib_class::LibClass),
}

impl DomInterface {
  /// Every hand-spelled interface, in declaration order (every variant but `Lib`): what `type_name::TypeName::new`
  /// reads, with the two generated tables' `ALL`, to refuse a lib spelling, so a named type never prints the text of
  /// a `TsType::Dom` or a `TsType::Lib`.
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
      DomInterface::Lib(class) => crate::domain::ts_module::lib_class::LibClass::text(class),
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
      DomInterface::Lib(class) => crate::domain::ts_module::lib_class::LibClass::is_node(class),
    }
  }

  /// Whether lib.webworker.d.ts declares the interface's class too, so a worker's script may name it: the
  /// capability audit admits such an interface where there is no DOM (the owner's ruling "Admit in_worker names").
  /// Exhaustive, so an interface added later is classified here first. dom-gen's agreement check holds each hand
  /// answer to the vendored lib.webworker.d.ts; a `Lib` class answers by its generated table.
  ///
  /// ```
  /// std::assert!(typewright::domain::ts_module::dom_interface::DomInterface::Response.in_worker());
  /// std::assert!(!typewright::domain::ts_module::dom_interface::DomInterface::Element.in_worker());
  /// ```
  pub const fn in_worker(self) -> bool {
    match self {
      DomInterface::Event | DomInterface::Response => true,
      DomInterface::Element
      | DomInterface::HtmlElement
      | DomInterface::HtmlVideoElement
      | DomInterface::MouseEvent
      | DomInterface::HtmlFormElement
      | DomInterface::HtmlInputElement
      | DomInterface::HtmlButtonElement
      | DomInterface::KeyboardEvent => false,
      DomInterface::Lib(class) => crate::domain::ts_module::lib_class::LibClass::in_worker(class),
    }
  }
  /// Whether this class is an element. Checked against the vendored heritage.
  pub const fn is_element(self) -> bool {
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
      DomInterface::Lib(class) => crate::domain::ts_module::lib_class::LibClass::is_element(class),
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

  #[test]
  fn a_lib_class_is_spelled_and_classified_by_its_generated_table() {
    // Test: `Lib(HtmlDivElement)` spells `HTMLDivElement` and is a node, `Lib(File)` spells `File` and is not, and
    // `instanceof` of each prints that spelling in both projections.
    // Justification: a `Lib` class is printed as a type and read as a global class, both from `text`; `is_node`
    // decides whether a `NodeListOf` may hold it, so a wrong answer would type a list of non-nodes.
    let div =
      super::DomInterface::Lib(crate::domain::ts_module::lib_class::LibClass::HtmlDivElement);
    let file = super::DomInterface::Lib(crate::domain::ts_module::lib_class::LibClass::File);
    std::assert_eq!((div.text(), div.is_node()), ("HTMLDivElement", true));
    std::assert_eq!((file.text(), file.is_node()), ("File", false));
    let name = match crate::domain::js_literal::js_ident::JsIdent::new("x") {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let module = crate::domain::ts_module::module::TsModule::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::binary(
          crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
          crate::domain::ts_module::expr::Expr::ident(name),
          crate::domain::ts_module::expr::Expr::dom_class(div),
        ),
      )],
    );
    let artifact = crate::domain::compile_native::compile_native(&module);
    for text in [artifact.ts(), artifact.js()] {
      std::assert_eq!(
        text,
        "(function () {\n  x instanceof HTMLDivElement;\n})();\n"
      );
    }
  }

  #[test]
  fn every_generated_spelling_is_a_plain_global_read_in_exactly_one_table() {
    // Test: every spelling of `LibClass`, `LibType` and `LibGeneric` is accepted by `JsIdent`, and the hand variants'
    // ten spellings and the three tables' spellings are all distinct (10 + 682 + 1,079 + 24 = 1,795, every type name
    // of lib.dom.d.ts). The worker facts hold for known names: the `Request` class and the `RequestInit` type are in
    // lib.webworker.d.ts, the `HTMLDivElement` class and the `ParentNode` type are not.
    // Justification: the owner's ruling "Two tables" gives each name one tree; a spelling in two tables would print one
    // text for two values, and one that is not a plain name could not be read as a global. `in_worker` is carried for
    // the audit's later change, so its answers must already be the file's.
    let mut seen = std::collections::BTreeSet::new();
    let spellings = ALL
      .iter()
      .map(|interface| super::DomInterface::text(*interface))
      .chain(
        crate::domain::ts_module::lib_class::LibClass::ALL
          .iter()
          .map(|class| class.text()),
      )
      .chain(
        crate::domain::ts_module::lib_type::LibType::ALL
          .iter()
          .map(|lib| lib.text()),
      )
      .chain(
        crate::domain::ts_module::lib_generic::LibGeneric::ALL
          .iter()
          .map(|generic| generic.text()),
      );
    for text in spellings {
      std::assert!(
        crate::domain::js_literal::js_ident::JsIdent::new(text).is_ok(),
        "{text}"
      );
      std::assert!(seen.insert(text), "{text} is spelled twice");
    }
    std::assert_eq!(seen.len(), 1795);
    std::assert!(crate::domain::ts_module::lib_class::LibClass::Request.in_worker());
    std::assert!(!crate::domain::ts_module::lib_class::LibClass::HtmlDivElement.in_worker());
    std::assert!(crate::domain::ts_module::lib_type::LibType::RequestInit.in_worker());
    std::assert!(!crate::domain::ts_module::lib_type::LibType::ParentNode.in_worker());
  }

  #[test]
  fn an_interface_is_in_a_worker_exactly_when_lib_webworker_declares_its_class() {
    // Test: of the ten hand interfaces exactly `Event` and `Response` are in a worker; a `Lib` class answers by its
    // generated table (`Request` is, `HTMLDivElement` is not).
    // Justification: the capability audit admits an interface in a worker's script by this answer (the owner's ruling
    // "Admit in_worker names"); a wrong `true` lets a page-only class into a worker, a wrong `false` refuses a class a
    // worker has. dom-gen's agreement check proves the hand answers against lib.webworker.d.ts itself.
    let in_worker: std::vec::Vec<&str> = ALL
      .iter()
      .filter(|interface| interface.in_worker())
      .map(|interface| interface.text())
      .collect();
    std::assert_eq!(in_worker, ["Event", "Response"]);
    std::assert!(
      super::DomInterface::Lib(crate::domain::ts_module::lib_class::LibClass::Request).in_worker()
    );
    std::assert!(
      !super::DomInterface::Lib(crate::domain::ts_module::lib_class::LibClass::HtmlDivElement)
        .in_worker()
    );
  }
}

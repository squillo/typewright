//! `render_marker`: the Rust items of one generated marker, before rustfmt.
//!
//! A marker is an uninhabited enum with the typed layer's marker impls: `Seal`, `Ty` (its `spelling`, the lib name
//! through its table, which names nothing a script declares), `NonNull`, one `Extends` per ancestor that has a
//! marker, and `InstanceClass` (its `interface`, the same table entry) when the name has a class. A dictionary that holds a literal type also says `Ty::widens`, so a `const` holding a literal of it is
//! annotated (the owner's ruling "Annotate the const"). rustfmt lays the text out, so the renderer does not track widths. The items go in the marker's own
//! file after `render_marker_doc`, or in its area's module file when the two would share a name.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-11-23T17:45:01Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "Annotate the const"): a LAST parameter `widens`, which gives the `Ty` impl `widens() -> true`, and its test.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): a marker's `Ty` gives `spelling` (`Ok(Spelling::plain(..))`) in place of `ts_type`, and its `InstanceClass` gives `interface` in place of `class_read`; the doc and the tests say so.

/// The items of the marker `rust` for the lib name `lib`, spelt by `spelling`, extending each of the marker paths
/// `extends` in order, whose `Ty` says it `widens` when `widens` is set.
pub fn render_marker(
  lib: &str,
  rust: &str,
  spelling: &crate::marker_spelling::MarkerSpelling,
  extends: &[std::string::String],
  widens: bool,
) -> std::string::String {
  let interface = |variant: &str| {
    std::format!("crate::domain::ts_module::dom_interface::DomInterface::{variant}")
  };
  let (ts_type, class) = match spelling {
    crate::marker_spelling::MarkerSpelling::Hand(variant) => (
      std::format!(
        "crate::domain::ts_module::types::TsType::Dom({})",
        interface(variant)
      ),
      std::option::Option::Some(interface(variant)),
    ),
    crate::marker_spelling::MarkerSpelling::Class(variant) => {
      let lib_class = interface(&std::format!(
        "Lib(crate::domain::ts_module::lib_class::LibClass::{variant})"
      ));
      (
        std::format!("crate::domain::ts_module::types::TsType::Dom({lib_class})"),
        std::option::Option::Some(lib_class),
      )
    }
    crate::marker_spelling::MarkerSpelling::Type(variant) => (
      std::format!(
        "crate::domain::ts_module::types::TsType::Lib(crate::domain::ts_module::lib_type::LibType::{variant})"
      ),
      std::option::Option::None,
    ),
  };
  let widening = if widens {
    "\n  fn widens() -> bool {\n    true\n  }\n"
  } else {
    ""
  };
  let mut text = std::format!(
    "/// The DOM's `{lib}`.\n#[derive(Debug)]\npub enum {rust} {{}}\n\nimpl crate::rust::seal::Seal for {rust} {{}}\n\nimpl crate::rust::ty::Ty for {rust} {{\n  fn spelling()\n  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {{\n    std::result::Result::Ok(crate::rust::spelling::Spelling::plain({ts_type}))\n  }}\n{widening}}}\n\nimpl crate::rust::non_null::NonNull for {rust} {{}}\n"
  );
  for parent in extends {
    text.push_str(&std::format!(
      "\nimpl crate::rust::extends::Extends<{parent}> for {rust} {{}}\n"
    ));
  }
  if let std::option::Option::Some(class) = class {
    text.push_str(&std::format!(
      "\nimpl crate::rust::instance_class::InstanceClass for {rust} {{\n  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface {{\n    {class}\n  }}\n}}\n"
    ));
  }
  text
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_lib_class_marker_spells_its_class_and_extends_each_parent() {
    // Test: a `LibClass` marker with two parents is the enum, `Seal`, `Ty` spelled through `DomInterface::Lib`,
    // `NonNull`, one `Extends` per parent in order, and `InstanceClass` naming the same table entry.
    // Justification: this is the whole of a generated marker; a missing `Extends` loses a subtype the file states,
    // and a class read of another entry would print `instanceof` of the wrong class.
    let text = super::render_marker(
      "HTMLDivElement",
      "HtmlDivElement",
      &crate::marker_spelling::MarkerSpelling::Class(std::string::String::from("HtmlDivElement")),
      &[
        std::string::String::from("crate::rust::html_element::HtmlElement"),
        std::string::String::from("crate::rust::dom::core::node::Node"),
      ],
      false,
    );
    std::assert_eq!(
      text,
      "/// The DOM's `HTMLDivElement`.\n#[derive(Debug)]\npub enum HtmlDivElement {}\n\nimpl crate::rust::seal::Seal for HtmlDivElement {}\n\nimpl crate::rust::ty::Ty for HtmlDivElement {\n  fn spelling()\n  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {\n    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(crate::domain::ts_module::types::TsType::Dom(crate::domain::ts_module::dom_interface::DomInterface::Lib(crate::domain::ts_module::lib_class::LibClass::HtmlDivElement))))\n  }\n}\n\nimpl crate::rust::non_null::NonNull for HtmlDivElement {}\n\nimpl crate::rust::extends::Extends<crate::rust::html_element::HtmlElement> for HtmlDivElement {}\n\nimpl crate::rust::extends::Extends<crate::rust::dom::core::node::Node> for HtmlDivElement {}\n\nimpl crate::rust::instance_class::InstanceClass for HtmlDivElement {\n  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface {\n    crate::domain::ts_module::dom_interface::DomInterface::Lib(crate::domain::ts_module::lib_class::LibClass::HtmlDivElement)\n  }\n}\n"
    );
  }

  #[test]
  fn a_hand_spelled_marker_reads_its_hand_variant_and_a_lib_type_has_no_class() {
    // Test: a `Hand` marker spells and names `DomInterface::HtmlFormElement`; a `Type` marker with no parent spells
    // `TsType::Lib(LibType::ParentNode)` and has neither an `Extends` nor an `InstanceClass` impl.
    // Justification: a hand-spelled name must print through the one hand table, and `instanceof ParentNode` is a
    // ReferenceError, so a class-less name may have no class read to build one from.
    let form = super::render_marker(
      "HTMLFormElement",
      "HtmlFormElement",
      &crate::marker_spelling::MarkerSpelling::Hand(std::string::String::from("HtmlFormElement")),
      &[],
      false,
    );
    std::assert!(form.contains("std::result::Result::Ok(crate::rust::spelling::Spelling::plain(crate::domain::ts_module::types::TsType::Dom(crate::domain::ts_module::dom_interface::DomInterface::HtmlFormElement)))\n"));
    std::assert!(form.contains("  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface {\n    crate::domain::ts_module::dom_interface::DomInterface::HtmlFormElement\n"));
    let parent = super::render_marker(
      "ParentNode",
      "ParentNode",
      &crate::marker_spelling::MarkerSpelling::Type(std::string::String::from("ParentNode")),
      &[],
      false,
    );
    std::assert!(parent.contains("std::result::Result::Ok(crate::rust::spelling::Spelling::plain(crate::domain::ts_module::types::TsType::Lib(crate::domain::ts_module::lib_type::LibType::ParentNode)))\n"));
    std::assert!(!parent.contains("Extends"));
    std::assert!(!parent.contains("InstanceClass"));
    std::assert!(parent.ends_with("impl crate::rust::non_null::NonNull for ParentNode {}\n"));
  }

  #[test]
  fn a_widening_marker_says_so_in_its_ty_impl() {
    // Test: with `widens`, the `Ty` impl of `ShadowRootInit` also has `fn widens() -> bool { true }`, after
    // `spelling`; without it, the impl has `spelling` only.
    // Justification: a dictionary that holds a literal type widens in an unannotated object literal, so its marker
    // must say so for `Block::constant` to annotate the `const` (the owner's ruling "Annotate the const").
    let spelling =
      crate::marker_spelling::MarkerSpelling::Type(std::string::String::from("ShadowRootInit"));
    std::assert!(super::render_marker("ShadowRootInit", "ShadowRootInit", &spelling, &[], true).contains("crate::domain::ts_module::lib_type::LibType::ShadowRootInit)))\n  }\n\n  fn widens() -> bool {\n    true\n  }\n}\n"));
    std::assert!(
      !super::render_marker("ShadowRootInit", "ShadowRootInit", &spelling, &[], false)
        .contains("widens")
    );
  }
}

//! `check_dom_interfaces`: each `DomInterface` variant's spelling and facts against the file.
//!
//! For a variant `V`:
//! - `DomInterface::V text`: `text` spells the lib type whose naming-rule name is `V`;
//! - `DomInterface::V is_node`: `is_node` is whether that type is `Node` or has `Node` among its ancestors;
//! - `DomInterface::V has_class` (when `DomInterface` has the fn): whether the file declares a constructor object
//!   (`declare var V: { prototype: V; new(..): V }`) for it.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// The findings for every `DomInterface` variant of `surface` against `declarations`.
pub fn check_dom_interfaces(
  declarations: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::vec::Vec<crate::finding::Finding> {
  let mut findings = std::vec::Vec::new();
  for interface in &surface.dom_interfaces {
    let named = lib_names.get(&interface.variant);
    findings.push(crate::finding::Finding {
      fact: std::format!("DomInterface::{} text", interface.variant),
      hand: interface.text.clone(),
      lib: named
        .cloned()
        .unwrap_or_else(|| std::format!("(no lib type named {})", interface.variant)),
      agrees: named == std::option::Option::Some(&interface.text),
      sound: std::vec::Vec::new(),
    });
    let node = interface.text == "Node"
      || crate::ancestors::ancestors(declarations, &interface.text)
        .iter()
        .any(|ancestor| ancestor == "Node");
    let mut facts = std::vec![("is_node", interface.is_node, node)];
    if let std::option::Option::Some(has_class) = interface.has_class {
      facts.push((
        "has_class",
        has_class,
        declarations.constructors.contains_key(&interface.text),
      ));
    }
    for (name, hand, lib) in facts {
      findings.push(crate::finding::Finding {
        fact: std::format!("DomInterface::{} {name}", interface.variant),
        hand: hand.to_string(),
        lib: lib.to_string(),
        agrees: hand == lib,
        sound: std::vec::Vec::new(),
      });
    }
  }
  findings
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_variant_spells_its_lib_type_and_answers_its_facts() {
    // Test: `Element` (a Node descendant with a constructor) and `Node` itself answering true agree, as does `Event`
    // (no Node, no constructor) answering false; a text that is not the lib name, a variant with no lib type, and
    // wrong `is_node` and `has_class` answers each disagree; `has_class` is a fact only where the table has it.
    // Justification: the core spells and classifies DOM types through this table; a wrong answer is a wrong
    // annotation or a wrong `instanceof` guard in every generated program.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface EventTarget {}\ninterface Node extends EventTarget {}\ninterface Element extends Node {}\ndeclare var Element: { prototype: Element; new(): Element; };\ninterface Event {}\ninterface HTMLElement extends Element {}\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let variant =
      |variant: &str, text: &str, is_node: bool, has_class: std::option::Option<bool>| {
        crate::hand_dom_interface::HandDomInterface {
          variant: std::string::String::from(variant),
          text: std::string::String::from(text),
          is_node,
          has_class,
        }
      };
    let surface = crate::hand_surface::HandSurface {
      dom_interfaces: std::vec![
        variant("Element", "Element", true, std::option::Option::Some(true)),
        variant("Node", "Node", true, std::option::Option::None),
        variant("Event", "Event", false, std::option::Option::Some(false)),
        variant(
          "HtmlElement",
          "HtmlElement",
          true,
          std::option::Option::None
        ),
        variant("Gone", "Gone", false, std::option::Option::None),
        variant(
          "EventTarget",
          "EventTarget",
          true,
          std::option::Option::Some(true)
        ),
      ],
      ..crate::hand_surface::HandSurface::default()
    };
    let findings: std::vec::Vec<(std::string::String, bool, std::string::String)> =
      super::check_dom_interfaces(&declarations, &surface, &lib_names)
        .into_iter()
        .map(|finding| (finding.fact, finding.agrees, finding.lib))
        .collect();
    let owned = |fact: &str, agrees: bool, lib: &str| {
      (
        std::string::String::from(fact),
        agrees,
        std::string::String::from(lib),
      )
    };
    std::assert_eq!(
      findings,
      [
        owned("DomInterface::Element text", true, "Element"),
        owned("DomInterface::Element is_node", true, "true"),
        owned("DomInterface::Element has_class", true, "true"),
        owned("DomInterface::Node text", true, "Node"),
        owned("DomInterface::Node is_node", true, "true"),
        owned("DomInterface::Event text", true, "Event"),
        owned("DomInterface::Event is_node", true, "false"),
        owned("DomInterface::Event has_class", true, "false"),
        owned("DomInterface::HtmlElement text", false, "HTMLElement"),
        owned("DomInterface::HtmlElement is_node", false, "false"),
        owned("DomInterface::Gone text", false, "(no lib type named Gone)"),
        owned("DomInterface::Gone is_node", true, "false"),
        owned("DomInterface::EventTarget text", true, "EventTarget"),
        owned("DomInterface::EventTarget is_node", false, "false"),
        owned("DomInterface::EventTarget has_class", false, "false"),
      ]
    );
  }
}

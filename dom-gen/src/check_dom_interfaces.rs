//! `check_dom_interfaces`: each `DomInterface` variant's spelling and facts against the file.
//!
//! For a variant `V`:
//! - `DomInterface::V text`: `text` spells the lib type whose naming-rule name is `V`;
//! - `DomInterface::V is_element`: whether the class is or extends Element;
//! - `DomInterface::V is_node`: `is_node` is whether that type is `Node` or has `Node` among its ancestors;
//! - `DomInterface::V has_class` (when `DomInterface` has the fn): whether the file declares a constructor object
//!   (`declare var V: { prototype: V; new(..): V }`) for it;
//! - `DomInterface::V in_worker` (when `DomInterface` has the fn): whether lib.webworker.d.ts declares a
//!   constructor object of the same name, which is how the generated `LibClass::in_worker` answers too.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-25T23:24:18Z @AI(typewright-v1 TW-7 step (e), on the owner's rulings "Admit in_worker names" and "Re-pin both"): `worker`, lib.webworker's model, a parameter appended last: a variant's `in_worker` (when `DomInterface` has the fn) is whether that file declares its constructor object; the fixture's literals gain `in_worker`, and a test, appended last, checks it.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through check dom interfaces.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The findings for every `DomInterface` variant of `surface` against `declarations` (lib.dom's model) and
/// `worker` (lib.webworker's).
pub fn check_dom_interfaces(
  declarations: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
  worker: &crate::declarations::Declarations,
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
    if let std::option::Option::Some(in_worker) = interface.in_worker {
      facts.push((
        "in_worker",
        in_worker,
        worker.constructors.contains_key(&interface.text),
      ));
    }
    if let Some(element) = interface.is_element {
      facts.push((
        "is_element",
        element,
        interface.text == "Element"
          || crate::ancestors::ancestors(declarations, &interface.text)
            .iter()
            .any(|ancestor| ancestor == "Element"),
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
          in_worker: std::option::Option::None,
          is_element: None,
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
      super::check_dom_interfaces(
        &declarations,
        &surface,
        &lib_names,
        &crate::declarations::Declarations::default(),
      )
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

  #[test]
  fn a_variants_in_worker_is_whether_lib_webworker_declares_its_class() {
    // Test: with a worker file declaring `Event`'s constructor object and not `Element`'s, `Event` answering true
    // and `Element` answering false agree, `Element` answering true disagrees, and a variant with no `in_worker`
    // answer has no such fact.
    // Justification: the owner's ruling "Admit in_worker names" has the audit admit a hand interface in a worker by
    // this answer; one the check did not hold to lib.webworker.d.ts could let a page-only class into a worker.
    let parsed = |text: &str| match crate::parse_declarations::parse_declarations(text) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let declarations = parsed(
      "interface EventTarget {}\ninterface Node extends EventTarget {}\ninterface Element extends Node {}\ninterface Event {}\n",
    );
    let worker = parsed(
      "interface Event {}\ndeclare var Event: { prototype: Event; new(type: string): Event; };\n",
    );
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let variant = |name: &str, is_node: bool, in_worker: std::option::Option<bool>| {
      crate::hand_dom_interface::HandDomInterface {
        variant: std::string::String::from(name),
        text: std::string::String::from(name),
        is_node,
        has_class: std::option::Option::None,
        in_worker,
        is_element: None,
      }
    };
    let surface = crate::hand_surface::HandSurface {
      dom_interfaces: std::vec![
        variant("Event", false, std::option::Option::Some(true)),
        variant("Element", true, std::option::Option::Some(false)),
        variant("Node", true, std::option::Option::None),
      ],
      ..crate::hand_surface::HandSurface::default()
    };
    let worker_facts =
      |surface: &crate::hand_surface::HandSurface| -> std::vec::Vec<(std::string::String, bool)> {
        super::check_dom_interfaces(&declarations, surface, &lib_names, &worker)
          .into_iter()
          .filter(|finding| finding.fact.ends_with(" in_worker"))
          .map(|finding| (finding.fact, finding.agrees))
          .collect()
      };
    let owned = |fact: &str, agrees: bool| (std::string::String::from(fact), agrees);
    std::assert_eq!(
      worker_facts(&surface),
      [
        owned("DomInterface::Event in_worker", true),
        owned("DomInterface::Element in_worker", true),
      ]
    );
    let wrong = crate::hand_surface::HandSurface {
      dom_interfaces: std::vec![variant("Element", true, std::option::Option::Some(true))],
      ..crate::hand_surface::HandSurface::default()
    };
    std::assert_eq!(
      worker_facts(&wrong),
      [owned("DomInterface::Element in_worker", false)]
    );
  }
}

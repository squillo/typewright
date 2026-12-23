//! `check_markers`: each hand marker's spelling and ancestry against its lib interface.
//!
//! For a marker `M` naming the lib interface `L`:
//! - `spelling of M`: `spelling` is `Dom(DomInterface::M)` (whose `text` the DomInterface facts check is `L`), or,
//!   for a class the core's table does not name, `Dom(DomInterface::Lib(LibClass::M))` (generated from the file, so
//!   its text is `L`); no kind excuses another;
//! - `M extends A`: each hand edge names one of `L`'s ancestors (the full closure, mixins included);
//! - `ancestors of M`: the hand's edges are all of `L`'s ancestors; a proper subset is `ancestors-subset`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): a marker spelled through `LibClass` (`HandSpelling::Lib`) agrees when the class is its own: its expected spelling is `DomInterface::Lib(LibClass::M)`; the test adds one that agrees and one that names another class.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): a spelling is `Dom` or `Lib` of a variant, or another `TsType`: `Absent` and the `no-spelling` kind are gone, so no kind excuses a spelling that disagrees; the doc says so, and the test's `Node` is spelled as itself.

/// The findings for every marker of `surface` against `declarations`.
pub fn check_markers(
  declarations: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::vec::Vec<crate::finding::Finding> {
  let mut findings = std::vec::Vec::new();
  for marker in &surface.markers {
    let spelled = match &marker.spelling {
      crate::hand_spelling::HandSpelling::Dom(variant) => std::format!("DomInterface::{variant}"),
      crate::hand_spelling::HandSpelling::Other => std::string::String::from("another TsType"),
      crate::hand_spelling::HandSpelling::Lib(class) => {
        std::format!("DomInterface::Lib(LibClass::{class})")
      }
    };
    let expected = match &marker.spelling {
      crate::hand_spelling::HandSpelling::Lib(_) => {
        std::format!("DomInterface::Lib(LibClass::{})", marker.name)
      }
      _ => std::format!("DomInterface::{}", marker.name),
    };
    findings.push(crate::finding::Finding {
      fact: std::format!("spelling of {}", marker.name),
      agrees: spelled == expected,
      hand: spelled,
      lib: expected,
      sound: std::vec::Vec::new(),
    });
    let lib_ancestors: std::collections::BTreeSet<std::string::String> =
      crate::ancestors::ancestors(declarations, &marker.lib)
        .into_iter()
        .collect();
    let mut hand_ancestors = std::collections::BTreeSet::new();
    for edge in &marker.extends {
      let named = lib_names.get(edge).cloned().unwrap_or_else(|| edge.clone());
      let found = lib_ancestors.contains(&named);
      findings.push(crate::finding::Finding {
        fact: std::format!("{} extends {edge}", marker.name),
        hand: named.clone(),
        lib: if found {
          named.clone()
        } else {
          std::format!("(not an ancestor of {})", marker.lib)
        },
        agrees: found,
        sound: std::vec::Vec::new(),
      });
      hand_ancestors.insert(named);
    }
    let listed = |names: &std::collections::BTreeSet<std::string::String>| {
      names
        .iter()
        .cloned()
        .collect::<std::vec::Vec<_>>()
        .join(", ")
    };
    findings.push(crate::finding::Finding {
      fact: std::format!("ancestors of {}", marker.name),
      hand: listed(&hand_ancestors),
      lib: listed(&lib_ancestors),
      agrees: hand_ancestors == lib_ancestors,
      sound: if hand_ancestors.is_subset(&lib_ancestors) {
        std::vec![crate::deviation_kind::DeviationKind::AncestorsSubset]
      } else {
        std::vec::Vec::new()
      },
    });
  }
  findings
}

#[cfg(test)]
mod tests {
  #[test]
  fn spellings_edges_and_ancestor_sets_are_compared_with_the_closure() {
    // Test: with HTMLElement extends Element, Mixin and Element extends Node extends EventTarget: a marker spelled
    // as itself with every ancestor agrees; one with only some is `ancestors-subset`; a spelling of another variant
    // or another TsType disagrees with no kind; a marker spelled through `LibClass` agrees
    // when the class is its own and disagrees with no kind when it is another; an edge to a non-ancestor disagrees and
    // makes the set no subset.
    // Justification: these are the marker facts the ledger names; a superset or a wrong edge would let a value be
    // upcast to a type it is not, which no kind may excuse.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface EventTarget {}\ninterface Node extends EventTarget {}\ninterface Mixin {}\ninterface Element extends Node {}\ninterface HTMLElement extends Element, Mixin {}\ninterface Event {}\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let marker = |name: &str,
                  lib: &str,
                  spelling: crate::hand_spelling::HandSpelling,
                  extends: &[&str]| crate::hand_marker::HandMarker {
      name: std::string::String::from(name),
      lib: std::string::String::from(lib),
      spelling,
      extends: extends
        .iter()
        .map(|edge| std::string::String::from(*edge))
        .collect(),
      file: std::string::String::from("m.rs"),
    };
    let dom =
      |variant: &str| crate::hand_spelling::HandSpelling::Dom(std::string::String::from(variant));
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![
        marker(
          "Element",
          "Element",
          dom("Element"),
          &["Node", "EventTarget"]
        ),
        marker(
          "HtmlElement",
          "HTMLElement",
          dom("HtmlElement"),
          &["Element", "EventTarget"]
        ),
        marker("Node", "Node", dom("Node"), &["EventTarget"]),
        marker("Mixin", "Mixin", dom("Element"), &[]),
        marker(
          "EventTarget",
          "EventTarget",
          crate::hand_spelling::HandSpelling::Lib(std::string::String::from("EventTarget")),
          &[]
        ),
        marker(
          "Node2",
          "Node",
          crate::hand_spelling::HandSpelling::Lib(std::string::String::from("Node")),
          &[]
        ),
        marker(
          "Event",
          "Event",
          crate::hand_spelling::HandSpelling::Other,
          &["EventTarget"]
        ),
      ],
      ..crate::hand_surface::HandSurface::default()
    };
    let findings: std::collections::BTreeMap<std::string::String, crate::finding::Finding> =
      super::check_markers(&declarations, &surface, &lib_names)
        .into_iter()
        .map(|finding| (finding.fact.clone(), finding))
        .collect();
    let verdict = |fact: &str| {
      findings.get(fact).map(|finding| {
        (
          finding.agrees,
          finding.sound.clone(),
          finding.hand.as_str(),
          finding.lib.as_str(),
        )
      })
    };
    let none = std::vec::Vec::new();
    std::assert_eq!(
      verdict("spelling of Element"),
      std::option::Option::Some((
        true,
        none.clone(),
        "DomInterface::Element",
        "DomInterface::Element"
      ))
    );
    std::assert_eq!(
      verdict("Element extends Node"),
      std::option::Option::Some((true, none.clone(), "Node", "Node"))
    );
    std::assert_eq!(
      verdict("ancestors of Element"),
      std::option::Option::Some((
        true,
        std::vec![crate::deviation_kind::DeviationKind::AncestorsSubset],
        "EventTarget, Node",
        "EventTarget, Node"
      ))
    );
    std::assert_eq!(
      verdict("ancestors of HtmlElement"),
      std::option::Option::Some((
        false,
        std::vec![crate::deviation_kind::DeviationKind::AncestorsSubset],
        "Element, EventTarget",
        "Element, EventTarget, Mixin, Node"
      ))
    );
    std::assert_eq!(
      verdict("spelling of Node"),
      std::option::Option::Some((
        true,
        none.clone(),
        "DomInterface::Node",
        "DomInterface::Node"
      ))
    );
    std::assert_eq!(
      verdict("spelling of Mixin"),
      std::option::Option::Some((
        false,
        none.clone(),
        "DomInterface::Element",
        "DomInterface::Mixin"
      ))
    );
    std::assert_eq!(
      verdict("ancestors of Mixin"),
      std::option::Option::Some((
        true,
        std::vec![crate::deviation_kind::DeviationKind::AncestorsSubset],
        "",
        ""
      ))
    );
    std::assert_eq!(
      verdict("spelling of Event"),
      std::option::Option::Some((false, none.clone(), "another TsType", "DomInterface::Event"))
    );
    std::assert_eq!(
      verdict("Event extends EventTarget"),
      std::option::Option::Some((
        false,
        none.clone(),
        "EventTarget",
        "(not an ancestor of Event)"
      ))
    );
    std::assert_eq!(
      verdict("ancestors of Event"),
      std::option::Option::Some((false, none.clone(), "EventTarget", ""))
    );
    std::assert_eq!(
      verdict("spelling of EventTarget"),
      std::option::Option::Some((
        true,
        none.clone(),
        "DomInterface::Lib(LibClass::EventTarget)",
        "DomInterface::Lib(LibClass::EventTarget)"
      ))
    );
    std::assert_eq!(
      verdict("spelling of Node2"),
      std::option::Option::Some((
        false,
        none,
        "DomInterface::Lib(LibClass::Node)",
        "DomInterface::Lib(LibClass::Node2)"
      ))
    );
    std::assert_eq!(findings.len(), 20);
  }
}

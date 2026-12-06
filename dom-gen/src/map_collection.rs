//! Map a generic collection only when the element satisfies its bound.
//!
//! Revision History
//! - 2026-11-29T19:21:47Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Maps the single checked element and records both required areas.
pub fn map_collection(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  name: &str,
  arguments: &[crate::lib_type::LibType],
) -> Option<crate::mapped_type::MappedType> {
  let collection = crate::collection::Collection::from_interface(dom.interfaces.get(name)?)?;
  let [
    crate::lib_type::LibType::Reference {
      name: element,
      arguments,
    },
  ] = arguments
  else {
    return None;
  };
  let (path, area) = places.get(element)?;
  let own_parameter = element == collection.parameter && path == element;
  if !arguments.is_empty()
    || !(own_parameter
      || element == collection.bound
      || crate::ancestors::ancestors(dom, element)
        .iter()
        .any(|ancestor| ancestor == collection.bound))
  {
    return None;
  }
  if collection.bound == "Element" && !own_parameter && !dom.constructors.contains_key(element) {
    return None;
  }
  let rust = crate::fold_type_name::fold_type_name(name);
  let module = crate::fold_member_name::fold_member_name(name);
  Some(crate::mapped_type::MappedType {
    rust: std::format!("crate::rust::dom::core::{module}::{rust}<{path}>"),
    areas: area
      .iter()
      .cloned()
      .chain(std::iter::once(std::string::String::from("core")))
      .collect(),
    nullable: false,
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn collection_mapping_checks_arity_bound_area_and_the_local_parameter() {
    // Test: map class and type-only nodes, an element and the collection's own parameter, and reject malformed arguments.
    // Justification: the generated return type must satisfy the Rust marker and use its element's feature.
    type Ty = crate::lib_type::LibType;
    let dom = crate::parse_declarations::parse_declarations(
      "type Start=string;
interface Node {}
interface Element extends Node {}
declare var Element: {prototype:Element};
interface Image extends Element {}
declare var Image:{prototype:Image};
interface ChildNode extends Node {}
interface ElementMixin extends Element {}
interface NodeListOf<TNode extends Node> extends NodeList {}
interface HTMLCollectionOf<T extends Element> extends HTMLCollectionBase {}",
    )
    .unwrap();
    let mut places = std::collections::BTreeMap::new();
    for (name, area) in [
      ("Node", None),
      ("Element", None),
      ("Image", Some("html")),
      ("ChildNode", Some("core")),
      ("ElementMixin", None),
      ("TNode", None),
      ("T", None),
      ("Other", None),
    ] {
      places.insert(
        name.to_owned(),
        (
          if name == "TNode" || name == "T" {
            name.to_owned()
          } else {
            std::format!("path::{name}")
          },
          area.map(str::to_owned),
        ),
      );
    }
    let named = |name: &str| Ty::Reference {
      name: name.to_owned(),
      arguments: vec![],
    };
    let map = |name, args: &[Ty]| super::map_collection(&dom, &places, name, args);
    for (head, module, rust, el, path, areas) in [
      (
        "NodeListOf",
        "node_list_of",
        "NodeListOf",
        "Node",
        "path::Node",
        vec!["core"],
      ),
      (
        "NodeListOf",
        "node_list_of",
        "NodeListOf",
        "ChildNode",
        "path::ChildNode",
        vec!["core"],
      ),
      (
        "NodeListOf",
        "node_list_of",
        "NodeListOf",
        "TNode",
        "TNode",
        vec!["core"],
      ),
      (
        "HTMLCollectionOf",
        "html_collection_of",
        "HtmlCollectionOf",
        "Element",
        "path::Element",
        vec!["core"],
      ),
      (
        "HTMLCollectionOf",
        "html_collection_of",
        "HtmlCollectionOf",
        "Image",
        "path::Image",
        vec!["core", "html"],
      ),
      (
        "HTMLCollectionOf",
        "html_collection_of",
        "HtmlCollectionOf",
        "T",
        "T",
        vec!["core"],
      ),
    ] {
      assert_eq!(
        map(head, &[named(el)]),
        Some(crate::mapped_type::MappedType {
          rust: std::format!("crate::rust::dom::core::{module}::{rust}<{path}>"),
          areas: areas.into_iter().map(str::to_owned).collect(),
          nullable: false
        })
      );
    }
    for (head, args) in [
      ("NodeListOf", vec![]),
      ("NodeListOf", vec![named("Node"), named("Node")]),
      ("NodeListOf", vec![named("Other")]),
      ("NodeListOf", vec![named("T")]),
      ("NodeListOf", vec![named("Missing")]),
      ("HTMLCollectionOf", vec![named("Node")]),
      ("HTMLCollectionOf", vec![named("ElementMixin")]),
      (
        "NodeListOf",
        vec![Ty::Reference {
          name: "Node".into(),
          arguments: vec![named("Node")],
        }],
      ),
      (
        "NodeListOf",
        vec![Ty::Union(vec![
          named("Node"),
          Ty::Keyword(crate::keyword::Keyword::Null),
        ])],
      ),
      (
        "NodeListOf",
        vec![Ty::Union(vec![named("Node"), named("ChildNode")])],
      ),
    ] {
      assert_eq!(map(head, &args), None, "{head} {args:?}");
    }
  }
}

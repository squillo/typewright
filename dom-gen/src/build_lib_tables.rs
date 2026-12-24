//! `build_lib_tables`: the lib names, split into the two generated tables.
//!
//! A name is a CLASS when lib.dom.d.ts declares a constructor object of that name (`declare var X: { prototype: X;
//! … }`), so `instanceof X` reads a real global; every other name (an interface with no
//! constructor object, a type alias) is a TYPE; a name with a type parameter that has no default is GENERIC, whatever
//! else it is, since it cannot be written without arguments. Each table keeps the ledger's order.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through build lib tables.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): an entry's `in_worker` is `worker_has`, the same rule moved there, which a marker's reach also reads; no table changes.

/// The entries of `order`, each placed by `dom` and given its `in_worker` from `worker`.
pub fn build_lib_tables(
  dom: &crate::declarations::Declarations,
  worker: &crate::declarations::Declarations,
  order: &[std::string::String],
) -> std::result::Result<crate::lib_tables::LibTables, crate::dom_gen_error::DomGenError> {
  let variants: std::collections::BTreeMap<std::string::String, std::string::String> =
    crate::lib_names::lib_names(dom)?
      .into_iter()
      .map(|(rust, lib)| (lib, rust))
      .collect();
  let mut tables = crate::lib_tables::LibTables::default();
  for name in order {
    let variant = variants
      .get(name)
      .ok_or_else(|| crate::dom_gen_error::DomGenError::Order {
        reason: std::format!("`{name}` is not a type name of lib.dom.d.ts"),
      })?;
    let is_class = dom.constructors.contains_key(name);
    let needs_arguments = dom
      .interfaces
      .get(name)
      .map(|interface| &interface.type_parameters)
      .into_iter()
      .chain(
        dom
          .type_aliases
          .get(name)
          .map(|alias| &alias.type_parameters),
      )
      .flatten()
      .any(|parameter| parameter.default.is_none());
    let ancestors = crate::ancestors::ancestors(dom, name);
    let entry = crate::lib_entry::LibEntry {
      variant: variant.clone(),
      text: name.clone(),
      in_worker: crate::worker_has::worker_has(dom, worker, name),
      is_node: name == "Node" || ancestors.iter().any(|ancestor| ancestor == "Node"),
      is_element: name == "Element" || ancestors.iter().any(|ancestor| ancestor == "Element"),
    };
    if needs_arguments {
      tables.generics.push(entry);
    } else if is_class {
      tables.classes.push(entry);
    } else {
      tables.types.push(entry);
    }
  }
  std::result::Result::Ok(tables)
}

#[cfg(test)]
mod tests {
  fn parsed(source: &str) -> crate::declarations::Declarations {
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  fn entry(
    variant: &str,
    text: &str,
    in_worker: bool,
    is_node: bool,
  ) -> crate::lib_entry::LibEntry {
    crate::lib_entry::LibEntry {
      variant: std::string::String::from(variant),
      text: std::string::String::from(text),
      in_worker,
      is_node,
      is_element: false,
    }
  }

  #[test]
  fn a_name_with_a_constructor_object_is_a_class_and_every_other_name_a_type() {
    // Test: with Node and HTMLDivElement (extends Node) declared with constructor objects, ParentNode an interface
    // with none, a `var Only` constructor object with no interface, and `type Alias`: in the order HTMLDivElement,
    // ParentNode, Node, Alias, the classes are HTMLDivElement then Node (both nodes), and the types ParentNode then
    // Alias (`Only` is no type name, so it is in neither). The worker declares Node's constructor object, an interface
    // ParentNode, an interface HTMLDivElement with no constructor object, and `type Alias`: Node and both types are
    // in the worker; HTMLDivElement, which has no class there, is not.
    // Justification: `DomInterface::Lib` may hold only a name `instanceof` can read, and `in_worker` must say whether
    // the worker has the thing the table holds (a class, or a type); a name in the wrong table, or the wrong worker
    // fact, is an unsound class read or a wrong audit later.
    let dom = parsed(
      "interface Node {}\ndeclare var Node: { prototype: Node; };\ninterface HTMLDivElement extends Node {}\ndeclare var HTMLDivElement: { prototype: HTMLDivElement; new(): HTMLDivElement; };\ninterface ParentNode {}\ndeclare var Only: { prototype: Node; };\ntype Alias = string;\n",
    );
    let worker = parsed(
      "interface Node {}\ndeclare var Node: { prototype: Node; };\ninterface ParentNode {}\ninterface HTMLDivElement {}\ntype Alias = number;\n",
    );
    let order: std::vec::Vec<std::string::String> =
      ["HTMLDivElement", "ParentNode", "Node", "Alias"]
        .iter()
        .map(|name| std::string::String::from(*name))
        .collect();
    std::assert_eq!(
      super::build_lib_tables(&dom, &worker, &order),
      std::result::Result::Ok(crate::lib_tables::LibTables {
        classes: std::vec![
          entry("HtmlDivElement", "HTMLDivElement", false, true),
          entry("Node", "Node", true, true),
        ],
        types: std::vec![
          entry("ParentNode", "ParentNode", true, false),
          entry("Alias", "Alias", true, false),
        ],
        generics: std::vec::Vec::new(),
      })
    );
    std::assert_eq!(
      super::build_lib_tables(&dom, &parsed(""), &order).map(|tables| tables
        .classes
        .iter()
        .chain(&tables.types)
        .any(|entry| entry.in_worker)),
      std::result::Result::Ok(false)
    );
  }

  #[test]
  fn an_ordered_name_the_file_does_not_declare_is_refused() {
    // Test: an order naming `Gone` over a file with only `A` is refused, naming it.
    // Justification: a variant must come from a declaration; emitting one for a name the file lacks would print a
    // type that does not exist.
    std::assert_eq!(
      super::build_lib_tables(
        &parsed("interface A {}\n"),
        &parsed(""),
        &[std::string::String::from("Gone")]
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Order {
        reason: std::string::String::from("`Gone` is not a type name of lib.dom.d.ts")
      })
    );
  }

  #[test]
  fn a_name_with_a_type_parameter_and_no_default_is_generic() {
    // Test: `interface List<T>` with a constructor object, `type Pair<A, B = A>`, `interface Opt<T = string>` and
    // `type Plain = string`: List and Pair (each has a parameter with no default) are generic, Opt (all defaulted)
    // and Plain are types, and nothing is a class.
    // Justification: `TsType::Lib` prints a bare name, and a bare `List` does not type-check; a generic must never
    // reach the types or the classes, while a fully defaulted one may be written bare.
    let dom = parsed(
      "interface List<T> {}\ndeclare var List: { prototype: List<any>; };\ntype Pair<A, B = A> = A;\ninterface Opt<T = string> {}\ntype Plain = string;\n",
    );
    let order: std::vec::Vec<std::string::String> = ["List", "Pair", "Opt", "Plain"]
      .iter()
      .map(|name| std::string::String::from(*name))
      .collect();
    match super::build_lib_tables(&dom, &parsed(""), &order) {
      std::result::Result::Ok(tables) => {
        let texts = |entries: &[crate::lib_entry::LibEntry]| -> std::vec::Vec<std::string::String> {
          entries.iter().map(|entry| entry.text.clone()).collect()
        };
        std::assert_eq!(texts(&tables.generics), ["List", "Pair"]);
        std::assert_eq!(texts(&tables.types), ["Opt", "Plain"]);
        std::assert!(tables.classes.is_empty());
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn collection_bound_tables_distinguish_nodes_and_elements() {
    // Test: classify Element itself, a descendant, a non-element node, and an unrelated type.
    // Justification: the checked model must use the correct bound for each collection.
    let dom = parsed(
      "type First=number;\ninterface Node {}\ninterface ChildNode extends Node {}\ninterface Element extends Node {}\ninterface Image extends Element {}\ninterface Other {}",
    );
    let names = ["Node", "ChildNode", "Element", "Image", "Other"].map(str::to_owned);
    let tables = super::build_lib_tables(&dom, &parsed(""), &names).unwrap();
    let rows = tables
      .types
      .iter()
      .map(|t| (t.is_node, t.is_element))
      .collect::<std::vec::Vec<_>>();
    assert_eq!(
      rows,
      [
        (true, false),
        (true, false),
        (true, true),
        (true, true),
        (false, false)
      ]
    );
    let text =
      crate::render_lib_enum::render_lib_enum("Probe", "", &tables.types, false, false, true);
    assert!(text.contains("fn is_element(self) -> bool") && !text.contains("fn is_node"));
    assert!(text.contains("Probe::Element | Probe::Image => true"));
  }
}

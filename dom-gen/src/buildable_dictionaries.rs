//! `buildable_dictionaries`: the dictionaries a script can build, so the ones that get a marker.
//!
//! A dictionary is buildable when every required member's type maps (the owner's ruling "Skip unmapped": a required
//! member that does not map means no builder, so members taking that dictionary wait). A required member may be
//! another dictionary, so the set is the least fixed point: it starts empty, and a dictionary joins once every
//! required member maps with the set so far counted as markers. Required members that form a cycle never join,
//! since no finite value has them. An optional member never decides; it only goes without a setter and a read.
//!
//! Revision History
//! - 2026-11-23T00:39:17Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): NEW.
//! - 2026-11-26T14:33:08Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "Swap to Missing[]"): the test uses `Missing[]` where it used `string[]` as a type that does not map, since arrays map now; no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The buildable dictionaries of `dom`, given `places` (the markers, as for `map_type`), in name order.
pub fn buildable_dictionaries(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
) -> std::collections::BTreeSet<std::string::String> {
  let candidates: std::vec::Vec<&std::string::String> = dom
    .interfaces
    .values()
    .filter(|interface| {
      interface.class == crate::interface_class::InterfaceClass::Dictionary
        && interface.type_parameters.is_empty()
    })
    .map(|interface| &interface.name)
    .collect();
  let mut known = places.clone();
  let mut buildable = std::collections::BTreeSet::new();
  loop {
    let joining: std::vec::Vec<&std::string::String> = candidates
      .iter()
      .copied()
      .filter(|name| !buildable.contains(*name))
      .filter(|name| {
        crate::dictionary_members::dictionary_members(dom, name)
          .iter()
          .filter(|(_, _, optional)| !optional)
          .all(|(_, ty, _)| crate::map_type::map_type(dom, &known, ty).is_some())
      })
      .collect();
    if joining.is_empty() {
      return buildable;
    }
    for name in joining {
      known.insert(name.clone(), (name.clone(), std::option::Option::None));
      buildable.insert(name.clone());
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_dictionary_joins_once_its_required_members_map_and_a_required_cycle_never_does() {
    // Test: `Plain` (required `string`, optional `Missing[]`), `Outer` (requires `Plain`, so it joins in the second
    // round), `Heir` (extends `Plain`, adds an optional `number`) and `Marked` (requires the marker `Node`) are
    // buildable; `Wide` (requires `Missing[]`), `Ping`/`Pong` (each requires the other), `Generic<T>` and the class
    // `Node` are not.
    // Justification: a dictionary with a marker but no way to build it would generate members no script can call; one
    // left out wrongly hides every member that takes it.
    let source = "interface Plain { a: string; b?: Missing[]; }\ninterface Outer { inner: Plain; }\ninterface Heir extends Plain { c?: number; }\ninterface Marked { node: Node; }\ninterface Wide { list: Missing[]; }\ninterface Ping { pong: Pong; }\ninterface Pong { ping: Ping; }\ninterface Generic<T> { value: string; }\ntype Gap = string;\ninterface Node { name: string; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = std::collections::BTreeMap::from([(
      std::string::String::from("Node"),
      (
        std::string::String::from("crate::rust::dom::core::node::Node"),
        std::option::Option::Some(std::string::String::from("core")),
      ),
    )]);
    std::assert_eq!(
      super::buildable_dictionaries(&dom, &places),
      ["Heir", "Marked", "Outer", "Plain"]
        .map(std::string::String::from)
        .into_iter()
        .collect()
    );
  }
}

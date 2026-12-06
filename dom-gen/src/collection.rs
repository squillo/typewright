//! The checked declarations of the two generic collection markers.
//!
//! Revision History
//! - 2026-11-29T19:21:47Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The one parameter, its bound and its base, taken from a supported declaration.
pub struct Collection<'a> {
  /// The declared element parameter.
  pub parameter: &'a str,
  /// The required DOM ancestor.
  pub bound: &'a str,
  /// The collection base that supplies inherited members.
  pub base: &'a str,
}

impl<'a> Collection<'a> {
  /// A changed declaration waits until the model can express its new contract.
  pub fn from_interface(interface: &'a crate::interface::Interface) -> Option<Self> {
    let (bound, base) = match interface.name.as_str() {
      "NodeListOf" => ("Node", "NodeList"),
      "HTMLCollectionOf" => ("Element", "HTMLCollectionBase"),
      _ => return None,
    };
    let [parameter] = interface.type_parameters.as_slice() else {
      return None;
    };
    let [parent] = interface.extends.as_slice() else {
      return None;
    };
    if interface.class != crate::interface_class::InterfaceClass::Other
      || parameter.default.is_some()
      || !matches!(&parameter.constraint, Some(crate::lib_type::LibType::Reference{name,arguments}) if name == bound && arguments.is_empty())
      || parent.name != base
      || !parent.arguments.is_empty()
    {
      return None;
    }
    Some(Self {
      parameter: &parameter.name,
      bound,
      base,
    })
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_two_checked_declarations_get_markers() {
    // Test: change the arity, default, class, constraint or heritage of a real collection head.
    // Justification: a changed generic must wait for a model rule that checks its actual bound.
    for source in [
      "interface Other<T extends Node> extends NodeList {}",
      "interface NodeListOf extends NodeList {}",
      "interface NodeListOf<T extends Node,U> extends NodeList {}",
      "interface NodeListOf<T extends Node = Node> extends NodeList {}",
      "interface NodeListOf<T extends Element> extends NodeList {}",
      "interface NodeListOf<T extends Node<string>> extends NodeList {}",
      "interface NodeListOf<T extends Node> {}",
      "interface NodeListOf<T extends Node> extends NodeList, Other {}",
      "interface NodeListOf<T extends Node> extends Other {}",
      "interface NodeListOf<T extends Node> extends NodeList<string> {}",
    ] {
      let dom = crate::parse_declarations::parse_declarations(&std::format!(
        "type Start = string;\n{source}"
      ))
      .unwrap();
      assert!(
        crate::generic_marker_names::generic_marker_names(&dom).is_empty(),
        "{source}"
      );
    }
    let source = "interface NodeListOf<TNode extends Node> extends NodeList {}";
    let dom = crate::parse_declarations::parse_declarations(source).unwrap();
    assert!(
      crate::generic_marker_names::generic_marker_names(&dom).is_empty(),
      "a dictionary"
    );
    let dom=crate::parse_declarations::parse_declarations(&std::format!("type Start = string;\n{source}\ninterface HTMLCollectionOf<T extends Element> extends HTMLCollectionBase {{}}")).unwrap();
    assert_eq!(
      crate::generic_marker_names::generic_marker_names(&dom),
      ["HTMLCollectionOf", "NodeListOf"]
    );
  }
}

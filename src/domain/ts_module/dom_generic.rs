//! Checked arguments of a generic DOM collection.
//!
//! Revision History
//! - 2026-11-29T19:20:19Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `HTMLCollectionOf` admits a type-only element (`TsType::Lib` whose `is_element` holds, `HTMLTableDataCellElement`), as lib.dom does, so every `HtmlCollectionOf<T>` marker is spelled; the test accepts one.

/// A generic DOM annotation with a checked head, arity and element bound.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DomGeneric<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  name: V::LibGeneric,
  arguments: std::vec::Vec<crate::domain::ts_module::types::TsType<V>>,
}

impl DomGeneric {
  /// Checks the declaration's bound. A class node list uses its original model tree.
  pub fn new(
    name: crate::domain::ts_module::lib_generic::LibGeneric,
    arguments: std::vec::Vec<crate::domain::ts_module::types::TsType>,
  ) -> Result<Self, crate::error::print_error::PrintError> {
    if !matches!(
      name,
      crate::domain::ts_module::lib_generic::LibGeneric::NodeListOf
        | crate::domain::ts_module::lib_generic::LibGeneric::HtmlCollectionOf
    ) {
      return Err(crate::error::print_error::PrintError::UnmodelledDomGeneric { name });
    }
    let [element] = arguments.as_slice() else {
      return Err(crate::error::print_error::PrintError::DomArgumentCount {
        name,
        count: arguments.len(),
      });
    };
    match (name, element) {
      (
        crate::domain::ts_module::lib_generic::LibGeneric::NodeListOf,
        crate::domain::ts_module::types::TsType::Dom(class),
      ) if class.is_node() => Err(crate::error::print_error::PrintError::DomClassNodeList { name }),
      (
        crate::domain::ts_module::lib_generic::LibGeneric::NodeListOf,
        crate::domain::ts_module::types::TsType::Lib(node),
      ) if node.is_node() => Ok(Self { name, arguments }),
      (
        crate::domain::ts_module::lib_generic::LibGeneric::HtmlCollectionOf,
        crate::domain::ts_module::types::TsType::Dom(class),
      ) if class.is_element() => Ok(Self { name, arguments }),
      (
        crate::domain::ts_module::lib_generic::LibGeneric::HtmlCollectionOf,
        crate::domain::ts_module::types::TsType::Lib(element),
      ) if element.is_element() => Ok(Self { name, arguments }),
      _ => Err(crate::error::print_error::PrintError::DomArgumentBound { name }),
    }
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> DomGeneric<V> {
  /// The collection declaration.
  pub fn name(&self) -> &V::LibGeneric {
    &self.name
  }
  /// The checked arguments in declaration order.
  pub fn arguments(&self) -> &[crate::domain::ts_module::types::TsType<V>] {
    &self.arguments
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn collection_arguments_are_checked_before_construction() {
    // Test: exercise each refusal and the accepted argument kinds, a type-only element (`LibType`) among them.
    // Justification: a direct model caller must obey the same bound and canonical form as a typed caller.
    type Ty = crate::domain::ts_module::types::TsType;
    type Head = crate::domain::ts_module::lib_generic::LibGeneric;
    type Class = crate::domain::ts_module::dom_interface::DomInterface;
    type Lib = crate::domain::ts_module::lib_type::LibType;
    type Error = crate::error::print_error::PrintError;
    let name = Head::NodeListOf;
    for count in [0, 2] {
      let error = super::DomGeneric::new(name, vec![Ty::Dom(Class::Element); count]).unwrap_err();
      assert_eq!(error, Error::DomArgumentCount { name, count });
      assert!(error.to_string().contains("NodeListOf"));
    }
    for (head, argument) in [
      (name, Ty::String),
      (name, Ty::Lib(Lib::RequestInit)),
      (name, Ty::Dom(Class::Response)),
      (
        Head::HtmlCollectionOf,
        Ty::Dom(Class::Lib(
          crate::domain::ts_module::lib_class::LibClass::Document,
        )),
      ),
      (Head::HtmlCollectionOf, Ty::Lib(Lib::ChildNode)),
      (Head::HtmlCollectionOf, Ty::Dom(Class::Element).or_null()),
    ] {
      let error = super::DomGeneric::new(head, vec![argument]).unwrap_err();
      assert_eq!(error, Error::DomArgumentBound { name: head });
      assert!(error.to_string().contains(head.text()));
    }
    let error = super::DomGeneric::new(name, vec![Ty::Dom(Class::Element)]).unwrap_err();
    assert_eq!(error, Error::DomClassNodeList { name });
    assert!(error.to_string().contains(name.text()));
    let name = Head::MessageEventTarget;
    let error = Ty::dom_of(name, vec![Ty::String]).unwrap_err();
    assert_eq!(error, Error::UnmodelledDomGeneric { name });
    assert!(error.to_string().contains(name.text()));
    for (name, element) in [
      (Head::NodeListOf, Ty::Lib(Lib::ChildNode)),
      (Head::HtmlCollectionOf, Ty::Dom(Class::Element)),
      (
        Head::HtmlCollectionOf,
        Ty::Lib(Lib::HtmlTableDataCellElement),
      ),
    ] {
      let checked = super::DomGeneric::new(name, vec![element.clone()]).expect("valid element");
      assert_eq!(checked.name(), &name);
      assert_eq!(checked.arguments(), std::slice::from_ref(&element));
      assert_eq!(Ty::dom_of(name, vec![element]), Ok(Ty::DomOf(checked)));
    }
  }
}

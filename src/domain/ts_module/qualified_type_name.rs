//! `QualifiedTypeName`: the name of a type reached through a namespace the program does not declare, such as
//! `chrome.runtime.Port` (`TsType::Qualified`): a namespace, then one or more members, joined by `.`.
//!
//! Built only by `QualifiedTypeName::new`, from a namespace and its first member; `member` adds one more. The
//! namespace is a `type_name::TypeName`, so it is never a keyword type or a type operator (`string`, `keyof`,
//! `readonly`, …), which TypeScript would read as something else before the dot, nor a name another variant spells.
//! Each member is a checked `JsIdent`. A qualified name always holds a dot and no other variant prints one, so it
//! never prints what another type prints, and two different names never print the same text (the design book ch15
//! §151). The name is ASCII, as every `JsIdent` is.
//!
//! Revision History
//! - 2026-12-10T02:52:57Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

/// The checked name of a type reached through a namespace.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct QualifiedTypeName {
  /// The namespace the reference starts at.
  namespace: crate::domain::ts_module::type_name::TypeName,
  /// The members after it, left to right; never empty.
  members: std::vec::Vec<crate::domain::js_literal::js_ident::JsIdent>,
}

impl QualifiedTypeName {
  /// `namespace.member`.
  ///
  /// ```
  /// let ident = |text: &str| typewright::domain::js_literal::js_ident::JsIdent::new(text).unwrap();
  /// let chrome = typewright::domain::ts_module::type_name::TypeName::new(ident("chrome")).unwrap();
  /// let port = typewright::domain::ts_module::qualified_type_name::QualifiedTypeName::new(chrome, ident("runtime"))
  ///   .member(ident("Port"));
  /// std::assert_eq!(port.namespace().ident().as_str(), "chrome");
  /// std::assert_eq!(port.members().len(), 2);
  /// ```
  pub fn new(
    namespace: crate::domain::ts_module::type_name::TypeName,
    member: crate::domain::js_literal::js_ident::JsIdent,
  ) -> QualifiedTypeName {
    QualifiedTypeName {
      namespace,
      members: std::vec![member],
    }
  }

  /// This name with `member` added after its last one: `chrome.runtime` with `Port` is `chrome.runtime.Port`.
  pub fn member(
    mut self,
    member: crate::domain::js_literal::js_ident::JsIdent,
  ) -> QualifiedTypeName {
    self.members.push(member);
    self
  }

  /// The namespace the reference starts at.
  pub fn namespace(&self) -> &crate::domain::ts_module::type_name::TypeName {
    &self.namespace
  }

  /// The members after the namespace, left to right; never empty.
  pub fn members(&self) -> &[crate::domain::js_literal::js_ident::JsIdent] {
    &self.members
  }
}

#[cfg(test)]
mod tests {
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    crate::domain::js_literal::js_ident::JsIdent::new(text).unwrap()
  }

  #[test]
  fn a_qualified_name_keeps_its_namespace_and_its_members_in_order() {
    // Test: `chrome` then `runtime` then `Port` keeps the namespace `chrome` and the members `runtime`, `Port`, in
    // that order; a name built with one member holds exactly that one.
    // Justification: the printer and both digests walk these parts in order, so a builder that dropped or reordered
    // a member would name another type.
    let chrome = crate::domain::ts_module::type_name::TypeName::new(ident("chrome")).unwrap();
    let one = super::QualifiedTypeName::new(chrome, ident("runtime"));
    std::assert_eq!(one.namespace().ident().as_str(), "chrome");
    std::assert_eq!(one.members(), &[ident("runtime")][..]);
    let port = one.member(ident("Port"));
    std::assert_eq!(port.members(), &[ident("runtime"), ident("Port")][..]);
  }
}

//! `InterfaceDecl`: `interface Name { a: T; b?: U; }`, a named object type (the owner's ruling "Both", given for the
//! declaration slice the a consumer lane's ports need).
//!
//! The name is a `TypeName`, so it is never a keyword type, a DOM interface or a generic the model spells with its
//! own variant. The members are `TypeMember`s, as in an object type (`TsType::ObjectOf`): a name a `.` could
//! read, an annotation, optional or not. A method is spelled as a property of a function type
//! (`run: (workflow: Workflow) => void`), which TypeScript checks strictly, unlike a method signature. There is
//! no `extends` and no type parameter.
//!
//! Built only by `InterfaceDecl::new`, which refuses two members with one name: TypeScript refuses the interface
//! (a duplicate identifier, TS2300), and the reader would not know which one was meant.
//!
//! TypeScript only: the JavaScript projection erases the declaration whole (`module_item::ModuleItem`).
//!
//! Revision History
//! - 2026-11-19T03:57:44Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `InterfaceDecl` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `name` and `members` are at every vocabulary, for the generic printer and audit; `new` stays Page's.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `interface name { members }`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InterfaceDecl<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  name: crate::domain::ts_module::type_name::TypeName,
  members: std::vec::Vec<crate::domain::ts_module::type_member::TypeMember<V>>,
}

impl InterfaceDecl {
  /// `interface name { members }`; refused when two members have one name.
  pub fn new(
    name: crate::domain::ts_module::type_name::TypeName,
    members: std::vec::Vec<crate::domain::ts_module::type_member::TypeMember>,
  ) -> std::result::Result<InterfaceDecl, crate::error::print_error::PrintError> {
    for (index, member) in members.iter().enumerate() {
      if members[..index]
        .iter()
        .any(|earlier| earlier.name == member.name)
      {
        return std::result::Result::Err(
          crate::error::print_error::PrintError::DuplicateTypeMember {
            name: std::string::String::from(member.name.as_str()),
          },
        );
      }
    }
    std::result::Result::Ok(InterfaceDecl { name, members })
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> InterfaceDecl<V> {
  /// The declared name.
  pub fn name(&self) -> &crate::domain::ts_module::type_name::TypeName {
    &self.name
  }

  /// The members, in order.
  pub fn members(&self) -> &[crate::domain::ts_module::type_member::TypeMember<V>] {
    &self.members
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_interface_refuses_two_members_with_one_name() {
    // Test: an interface whose third member repeats the first one's name is refused naming it, an optional and a
    // required member included; distinct names are accepted and kept in order.
    // Justification: TypeScript refuses a duplicate identifier in an interface (TS2300), and a reader of the model
    // could not tell which of the two types was meant.
    let member = |name: &str, optional: bool| {
      crate::domain::ts_module::member_name::MemberName::new(name).map(|name| {
        crate::domain::ts_module::type_member::TypeMember {
          name,
          ty: crate::domain::ts_module::types::TsType::Number,
          optional,
        }
      })
    };
    let built = (|| -> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
      let name = crate::domain::ts_module::type_name::TypeName::new(
        crate::domain::js_literal::js_ident::JsIdent::new("Port")?,
      )?;
      std::assert_eq!(
        super::InterfaceDecl::new(
          name.clone(),
          std::vec![member("a", false)?, member("b", false)?, member("a", true)?],
        ),
        std::result::Result::Err(crate::error::print_error::PrintError::DuplicateTypeMember {
          name: std::string::String::from("a"),
        })
      );
      let members = std::vec![member("a", false)?, member("b", true)?];
      let declared = super::InterfaceDecl::new(name.clone(), members.clone())?;
      std::assert_eq!(declared.members(), members.as_slice());
      std::assert_eq!(declared.name(), &name);
      std::result::Result::Ok(())
    })();
    std::assert!(built.is_ok(), "{built:?}");
  }
}

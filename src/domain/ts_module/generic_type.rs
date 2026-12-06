//! `GenericType`: a named type with type arguments, `Name<A, B>` (`TsType::Generic`), such as `Map<string, Point>`.
//!
//! Built only by `GenericType::new`, which refuses an empty argument list with `PrintError::NoTypeArguments`:
//! `Name<>` is a syntax error, and a name with no argument is `TsType::Named`. The name is a
//! `type_name::TypeName`, so it is never one of the generics the model spells with its own variant (`Promise`,
//! `Record`, `NodeListOf`, `Array`). Nothing here checks the arguments against the declaration's type parameters:
//! the declaration is the reader's, and the model does not see it.
//!
//! Revision History
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types, on the owner's ruling (2026-11-18, "One neutral
//!   word")): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `GenericType` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `name` and `arguments` are at every vocabulary, for the generic printer and audit; `new` stays Page's.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A named type with at least one type argument.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GenericType<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The type's name.
  name: crate::domain::ts_module::type_name::TypeName,
  /// The type arguments, in order; never empty.
  arguments: std::vec::Vec<crate::domain::ts_module::types::TsType<V>>,
}

impl GenericType {
  /// `name<arguments>`, or `PrintError::NoTypeArguments` when `arguments` is empty.
  ///
  /// ```
  /// let map = typewright::domain::ts_module::type_name::TypeName::new(
  ///   typewright::domain::js_literal::js_ident::JsIdent::new("Map").unwrap(),
  /// )
  /// .unwrap();
  /// std::assert!(typewright::domain::ts_module::generic_type::GenericType::new(
  ///   map.clone(),
  ///   std::vec![typewright::domain::ts_module::types::TsType::String],
  /// )
  /// .is_ok());
  /// std::assert!(
  ///   typewright::domain::ts_module::generic_type::GenericType::new(map, std::vec::Vec::new()).is_err()
  /// );
  /// ```
  pub fn new(
    name: crate::domain::ts_module::type_name::TypeName,
    arguments: std::vec::Vec<crate::domain::ts_module::types::TsType>,
  ) -> std::result::Result<GenericType, crate::error::print_error::PrintError> {
    match arguments.is_empty() {
      true => {
        std::result::Result::Err(crate::error::print_error::PrintError::NoTypeArguments { name })
      }
      false => std::result::Result::Ok(GenericType { name, arguments }),
    }
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> GenericType<V> {
  /// The type's name.
  pub fn name(&self) -> &crate::domain::ts_module::type_name::TypeName {
    &self.name
  }

  /// The type arguments, in order; never empty.
  pub fn arguments(&self) -> &[crate::domain::ts_module::types::TsType<V>] {
    &self.arguments
  }
}

#[cfg(test)]
mod tests {
  fn name(text: &str) -> crate::domain::ts_module::type_name::TypeName {
    crate::domain::ts_module::type_name::TypeName::new(
      crate::domain::js_literal::js_ident::JsIdent::new(text).unwrap(),
    )
    .unwrap()
  }

  #[test]
  fn arguments_are_kept_in_order_and_an_empty_list_is_refused() {
    // Test: `Map<string, number>` keeps its name and both arguments in order; `Map<>` is refused with
    // `NoTypeArguments` naming `Map`, whose message names it too.
    // Justification: argument order is meaning (`Map<K, V>`), and an empty list prints `Map<>`, which does not
    // parse.
    type Ty = crate::domain::ts_module::types::TsType;
    let built = super::GenericType::new(name("Map"), std::vec![Ty::String, Ty::Number]).unwrap();
    std::assert_eq!(built.name(), &name("Map"));
    std::assert_eq!(built.arguments(), &[Ty::String, Ty::Number][..]);
    std::assert_eq!(
      super::GenericType::new(name("Map"), std::vec::Vec::new()),
      std::result::Result::Err(crate::error::print_error::PrintError::NoTypeArguments {
        name: name("Map")
      })
    );
    let message =
      crate::error::print_error::PrintError::NoTypeArguments { name: name("Map") }.to_string();
    std::assert!(message.contains("`Map`"), "{message}");
  }
}

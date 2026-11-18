//! `TypeName`: the name of a type the model has no variant for, such as an interface or a type alias the script's
//! reader declares (`Point`, `HTMLDivElement`), printed bare (`TsType::Named`) or with type arguments
//! (`generic_type::GenericType`).
//!
//! Built only by `TypeName::new`, which takes a checked `JsIdent` and refuses a name some other variant already
//! spells, with `PrintError::ReservedTypeName`. That keeps one spelling per type, so two different values never
//! print the same text (SQUILLO_BOOK ch15 §151):
//!
//! - a predefined type keyword (`any`, `bigint`, `boolean`, `never`, `number`, `object`, `string`, `symbol`,
//!   `unknown`), which TypeScript reads as the keyword type, not a reference; `void`, `null`, `this` and
//!   `undefined` are already refused by `JsIdent`;
//! - a type operator (`keyof`, `readonly`, `unique`, `infer`), which TypeScript reads as the start of another
//!   type;
//! - a DOM interface's spelling (`DomInterface::ALL`), which is `TsType::Dom`'s;
//! - `Promise`, `Record`, `NodeListOf` and `Array`, the generics the model spells with their own variants
//!   (`Array` as `T[]`).
//!
//! The name is ASCII, as every `JsIdent` is.
//!
//! Revision History
//! - 2026-11-18T13:04:00Z @AI(PRD-875-EXT TW-11 L10, named types, on Scott's ruling (2026-11-18, "One neutral
//!   word")): NEW.

/// The words a type name may not be, other than DOM spellings: the predefined type keywords and the type
/// operators `JsIdent` accepts, and the generics the model spells with their own variants.
const RESERVED: [&str; 17] = [
  "any",
  "bigint",
  "boolean",
  "never",
  "number",
  "object",
  "string",
  "symbol",
  "unknown",
  "keyof",
  "readonly",
  "unique",
  "infer",
  "Promise",
  "Record",
  "NodeListOf",
  "Array",
];

/// The checked name of a type the model has no variant for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeName {
  /// The name, already checked.
  name: crate::domain::js_literal::js_ident::JsIdent,
}

impl TypeName {
  /// `name` as a type name, or `PrintError::ReservedTypeName` when another variant spells it.
  ///
  /// ```
  /// let point = typewright::domain::js_literal::js_ident::JsIdent::new("Point").unwrap();
  /// std::assert!(typewright::domain::ts_module::type_name::TypeName::new(point).is_ok());
  /// let string = typewright::domain::js_literal::js_ident::JsIdent::new("string").unwrap();
  /// std::assert!(typewright::domain::ts_module::type_name::TypeName::new(string).is_err());
  /// ```
  pub fn new(
    name: crate::domain::js_literal::js_ident::JsIdent,
  ) -> std::result::Result<TypeName, crate::error::print_error::PrintError> {
    let text = name.as_str();
    let dom = crate::domain::ts_module::dom_interface::DomInterface::ALL
      .iter()
      .any(|interface| interface.text() == text);
    match dom || RESERVED.contains(&text) {
      true => {
        std::result::Result::Err(crate::error::print_error::PrintError::ReservedTypeName { name })
      }
      false => std::result::Result::Ok(TypeName { name }),
    }
  }

  /// The name.
  pub fn ident(&self) -> &crate::domain::js_literal::js_ident::JsIdent {
    &self.name
  }
}

#[cfg(test)]
mod tests {
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    crate::domain::js_literal::js_ident::JsIdent::new(text).unwrap()
  }

  #[test]
  fn a_name_no_other_variant_spells_is_kept_as_given() {
    // Test: `Point`, `HTMLDivElement`, `Map`, `ReadonlyArray`, `Elements` and `promise` are built and keep their text.
    // Justification: only the reserved spellings are refused; a DOM interface the model has no variant for, a
    // longer name that starts with a reserved one, and a reserved word in another case are all ordinary names.
    for text in [
      "Point",
      "HTMLDivElement",
      "Map",
      "ReadonlyArray",
      "Elements",
      "promise",
    ] {
      let built = super::TypeName::new(ident(text));
      std::assert_eq!(
        built.as_ref().map(|name| name.ident().as_str()),
        std::result::Result::Ok(text),
        "{text}"
      );
    }
  }

  #[test]
  fn a_keyword_an_operator_a_dom_spelling_and_a_modelled_generic_are_refused() {
    // Test: every reserved word and every DOM spelling is refused with `ReservedTypeName` naming it, and its
    // message names it too.
    // Justification: each of these is already spelled by another variant or read by TypeScript as something
    // other than a reference, so accepting one would print one text for two values or a different type. The
    // list is written out here, not read from `RESERVED`, so a word dropped from it fails this test.
    for text in [
      "any",
      "bigint",
      "boolean",
      "never",
      "number",
      "object",
      "string",
      "symbol",
      "unknown",
      "keyof",
      "readonly",
      "unique",
      "infer",
      "Promise",
      "Record",
      "NodeListOf",
      "Array",
      "Element",
      "HTMLElement",
      "HTMLVideoElement",
      "Event",
      "MouseEvent",
      "HTMLFormElement",
      "HTMLInputElement",
      "HTMLButtonElement",
      "KeyboardEvent",
      "Response",
    ] {
      std::assert_eq!(
        super::TypeName::new(ident(text)),
        std::result::Result::Err(crate::error::print_error::PrintError::ReservedTypeName {
          name: ident(text)
        }),
        "{text}"
      );
    }
    let message = crate::error::print_error::PrintError::ReservedTypeName {
      name: ident("Promise"),
    }
    .to_string();
    std::assert!(message.contains("`Promise`"), "{message}");
  }
}

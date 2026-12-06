//! `TypeName`: the name of a type the model has no variant for, such as an interface or a type alias the script's
//! reader declares (`Point`, `Account`), printed bare (`TsType::Named`) or with type arguments
//! (`generic_type::GenericType`).
//!
//! Built only by `TypeName::new`, which takes a checked `JsIdent` and refuses a name some other variant already
//! spells, with `PrintError::ReservedTypeName`. That keeps one spelling per type, so two different values never
//! print the same text (the design book ch15 §151):
//!
//! - a predefined type keyword (`any`, `bigint`, `boolean`, `never`, `number`, `object`, `string`, `symbol`,
//!   `unknown`), which TypeScript reads as the keyword type, not a reference; `void`, `null`, `this` and
//!   `undefined` are already refused by `JsIdent`;
//! - a type operator (`keyof`, `readonly`, `unique`, `infer`), which TypeScript reads as the start of another
//!   type;
//! - a DOM interface's spelling (`DomInterface::ALL`), which is `TsType::Dom`'s;
//! - every other type name of lib.dom.d.ts (`lib_class::LibClass::ALL`, `lib_type::LibType::ALL` and
//!   `lib_generic::LibGeneric::ALL`), which is `TsType::Dom(DomInterface::Lib(..))`'s or `TsType::Lib`'s, or (for a
//!   name that needs a type argument) a later generic variant's (the owner's ruling "Refuse every lib name": a script's
//!   own `interface Text {}` would silently merge with the DOM's);
//! - `Promise`, `Record`, `NodeListOf`, `Array` and `ReadonlyArray`, the generics the model spells with their own
//!   variants (`Array` as `T[]`, `ReadonlyArray` as `readonly T[]`).
//!
//! The name is ASCII, as every `JsIdent` is.
//!
//! Revision History
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types, on the owner's ruling (2026-11-18, "One neutral
//!   word")): NEW.
//! - 2026-11-21T01:16:04Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): `new` also refuses every name of the three generated lib tables (`LibClass::ALL`, `LibType::ALL`, `LibGeneric::ALL`); the one pinned expected value the owner's ruling permits changes: `HTMLDivElement` moves from the accepted test to a refused one.
//! - 2026-11-26T13:31:07Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "Reserve and re-pin"): `ReadonlyArray`, appended last to `RESERVED`, which `TsType::ReadonlyArrayOf` spells as `readonly T[]`; the one pinned expected value the ruling permits changes: `ReadonlyArray` moves from the accepted test to the refused one.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The words a type name may not be, other than DOM spellings: the predefined type keywords and the type
/// operators `JsIdent` accepts, and the generics the model spells with their own variants.
const RESERVED: [&str; 18] = [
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
  "ReadonlyArray",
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
      .any(|interface| interface.text() == text)
      || crate::domain::ts_module::lib_class::LibClass::ALL
        .iter()
        .any(|class| class.text() == text)
      || crate::domain::ts_module::lib_type::LibType::ALL
        .iter()
        .any(|lib| lib.text() == text)
      || crate::domain::ts_module::lib_generic::LibGeneric::ALL
        .iter()
        .any(|generic| generic.text() == text);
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
    // Test: `Point`, `Map`, `Elements` and `promise` are built and keep their text.
    // Justification: only the reserved spellings are refused; a name of the language's own library (not lib.dom's),
    // a longer name that starts with a reserved one, and a reserved word in another case are all ordinary names.
    // (`HTMLDivElement` was accepted here until the owner's ruling "Refuse every lib name", and `ReadonlyArray` until
    // the owner's ruling "Reserve and re-pin"; both are refused below.)
    for text in ["Point", "Map", "Elements", "promise"] {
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
      "ReadonlyArray",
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

  #[test]
  fn every_lib_dom_name_is_refused_whichever_table_holds_it() {
    // Test: the classes `HTMLDivElement`, `Node`, `File` and `Text` (in `LibClass`) and the types `ParentNode`,
    // `RequestInit` and `BufferSource` (in `LibType`), and the generics `HTMLCollectionOf` and
    // `ReadableStreamReadResult` (in `LibGeneric`), are refused with `ReservedTypeName`, and so is every name of the
    // three generated tables.
    // Justification: the owner's ruling "Refuse every lib name": one spelling per type, so a lib name prints only from its
    // own variant, and a script's own declaration of one can never merge with the DOM's.
    for text in [
      "HTMLDivElement",
      "Node",
      "File",
      "Text",
      "ParentNode",
      "RequestInit",
      "BufferSource",
      "HTMLCollectionOf",
      "ReadableStreamReadResult",
    ] {
      std::assert_eq!(
        super::TypeName::new(ident(text)),
        std::result::Result::Err(crate::error::print_error::PrintError::ReservedTypeName {
          name: ident(text)
        }),
        "{text}"
      );
    }
    for text in crate::domain::ts_module::lib_class::LibClass::ALL
      .iter()
      .map(|class| class.text())
      .chain(
        crate::domain::ts_module::lib_type::LibType::ALL
          .iter()
          .map(|lib| lib.text()),
      )
      .chain(
        crate::domain::ts_module::lib_generic::LibGeneric::ALL
          .iter()
          .map(|generic| generic.text()),
      )
    {
      std::assert!(super::TypeName::new(ident(text)).is_err(), "{text}");
    }
  }
}

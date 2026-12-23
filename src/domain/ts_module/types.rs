//! `TsType`, the ONE TypeScript type-syntax printer's model: types for script locals only.
//!
//! TypeScript-only (it stays out of the language-neutral `expr`/`stmt`, the owner's F3). Types for
//! script locals only: Snapp wire-record types are the nlang_x engine's and N Lang's, imported and
//! never printed here (plan D1, M1B; UCE-JOINT question 7: the engine's TypeScript target prints
//! type SYNTAX through this one printer).
//!
//! The body model refers to a `TsType` from exactly two annotation slots, a `Binding`'s (`binding`)
//! and an arrow's return (`expr::Expr::Arrow`). The JavaScript projection erases both, and the
//! Python printer (W5-HERMES) maps or refuses each type. A type assertion is an expression, `Expr::As`.
//!
//! CLOSED: the DOM interfaces the first generated seam needs (`Dom`, spelled by
//! `dom_interface::DomInterface`'s one table, the same text an `instanceof` class read prints),
//! `void`, `null` and a binary union. A type named by caller text (`Named`, `Generic`) is a checked
//! `type_name::TypeName`, which refuses every spelling another variant prints. A union
//! is printed right-nested flat and left-nested in parentheses (`type_printer`), so the printer is
//! total and injective with no validating constructor. M1B's remaining members (`string`, `number`,
//! `boolean`, `undefined`, `unknown`, arrays, `NodeListOf<T>`, function and record types for locals,
//! the predefined-type-name refusal for declared type names, plan §8.3 O-18) are LAST-POSITION
//! variants (ch15 §172).
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `TsType::{Element, HtmlElement, HtmlVideoElement, Event, MouseEvent, Void, Null, Union}`
//!   with `union` and `or_null`.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): the five DOM variants fold into
//!   `Dom(DomInterface)`, so the type and the `instanceof` class read print from one table (never
//!   shipped, so no LAST-POSITION break). W0-A's F3 sentence is restored verbatim; the type-assertion
//!   slot is gone with `Expr::TypeAssertion`.
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `String`, `Number` and `Boolean`
//!   appended LAST — the three primitive annotations the second generated seam's parameters take
//!   (M1B's listed members, three of them).
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-17T19:40:00Z @AI(typewright-v1 TW-11 L10): `Undefined`, `Unknown`, `ArrayOf`, `PromiseOf` and `RecordOf`, appended last, with `array`, `promise` and `record`.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): `Any`, `FunctionOf` and `ObjectOf`, appended last, with `function` and `object`.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): `NodeListOf`, appended last, with `node_list`; the module paragraph no longer says there is no type-assertion node (`Expr::As` is one).
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types, on the owner's ruling (2026-11-18, "One neutral word")): `Named` and `Generic`, appended last; the CLOSED paragraph names the checked `TypeName` in place of "nothing is open-ended".
//! - 2026-11-19T04:42:12Z @AI(typewright-v1, literal types, for the a consumer lane's ports (a `Result` as a tagged union, a closed refusal set as a union of string literals); the owner's word "work this together" via the a consumer lane): `StringLiteral` and `BooleanLiteral`, appended last.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `TsType` gains the vocabulary parameter `V` (default `Page`); `Dom` holds `V::Interface` and `NodeListOf` holds `V::NodeInterface`, and every carried model type is at `V`.
//! - 2026-11-21T01:11:43Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): `Lib(V::LibType)`, appended last: a lib.dom type name with no global class (the owner's ruling "Two tables"), spelled by the vocabulary's `lib_type_text`.
//! - 2026-11-26T13:31:07Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "New `TsReadonlyArray<T>`" and "Reserve and re-pin"): `ReadonlyArrayOf`, appended last: `readonly T[]`, the type of an array the program reads but does not change; its builder `readonly_array` and a test, appended last.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): choose the canonical checked collection tree.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:53:19Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `Qualified`, appended last: a type reached through a namespace, `chrome.runtime.Port`.
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): `Never` (G24) and `FunctionWithRest` (G25), appended last: `never`, and a function type whose last parameter is a rest, holding the rest's ELEMENT type so the printer writes `E[]` and no other rest type can be built; its builder `function_with_rest`, appended last.
//! - 2026-12-22T03:36:29Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `Import`, appended last: `import('specifier').Name`, the type a module exports, named with no import declaration, so a shared decode in a script that cannot import aliases its ts-rs types with it.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `TypeofGlobalThis` and `TypeofClass`, appended last: `typeof globalThis` and `typeof C`, the spellings of `GlobalThis` and of a class's value `ClassOf<C>`.

/// A TypeScript type, for an annotation slot.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TsType<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// A DOM interface (`Element`, `HTMLVideoElement`, …), spelled by `DomInterface::text`.
  Dom(V::Interface),
  /// `void` (a function that returns nothing).
  Void,
  /// `null`.
  Null,
  /// `left | right`.
  Union(std::boxed::Box<TsType<V>>, std::boxed::Box<TsType<V>>),
  /// `string`.
  String,
  /// `number`.
  Number,
  /// `boolean`.
  Boolean,
  /// `undefined`. Appended last (TW-11 L10), as the four below.
  Undefined,
  /// `unknown`: a value that must be narrowed before it is used.
  Unknown,
  /// `T[]`. An element that is a union prints in parentheses, `(A | B)[]`.
  ArrayOf(std::boxed::Box<TsType<V>>),
  /// `Promise<T>`, the type an async function returns.
  PromiseOf(std::boxed::Box<TsType<V>>),
  /// `Record<string, T>`: an object read by string keys, every value a `T`.
  RecordOf(std::boxed::Box<TsType<V>>),
  /// `any`: a value TypeScript does not check. Appended last (TW-11 L10), as the two below.
  Any,
  /// `(name: T, …) => R`, the type of a function. Every parameter is named and annotated, as a function type
  /// requires. It is printed in parentheses wherever the bare form would read as another type: as a union
  /// member (`(() => void) | null`), as an array element and as a return annotation.
  FunctionOf {
    /// The parameters, each a name and its type.
    params: std::vec::Vec<(crate::domain::js_literal::js_ident::JsIdent, TsType<V>)>,
    /// What the function returns.
    returns: std::boxed::Box<TsType<V>>,
  },
  /// `{ name: T; other?: U }`, an object type (`type_member::TypeMember`); `{}` when it has no member.
  ObjectOf(std::vec::Vec<crate::domain::ts_module::type_member::TypeMember<V>>),
  /// `NodeListOf<T>`, what `querySelectorAll` returns, holding a node interface (`node_interface::NodeInterface`,
  /// which cannot be an event or a response). Appended last (TW-11 L10).
  NodeListOf(V::NodeInterface),
  /// A type the model has no variant for, by its name (`Point`, `HTMLDivElement`): an interface or a type alias the
  /// reader declares. The name is a `TypeName`, which refuses a spelling another variant prints. Appended last
  /// (TW-11 L10), as the one below.
  Named(crate::domain::ts_module::type_name::TypeName),
  /// `Name< A, B>`, a named type with type arguments (`generic_type::GenericType`, never empty).
  Generic(crate::domain::ts_module::generic_type::GenericType<V>),
  /// `'text'`, the type of exactly one string, printed by the one string encoder. A union of them is a closed set
  /// of names (`'NotFound' | 'Busy'`). Appended last, as the one below.
  StringLiteral(std::string::String),
  /// `true` or `false`, the type of exactly one boolean: the tag of a tagged union (`{ ok: true; … }`).
  BooleanLiteral(bool),
  /// A lib.dom type name with no global class (`ParentNode`, `RequestInit`, `BufferSource`, …), spelled by the
  /// vocabulary's `lib_type_text` (`Page`'s is the generated `lib_type::LibType`). A type only: a name with a class is
  /// `Dom(DomInterface::Lib(..))`, so no name has two trees (the owner's ruling "Two tables").
  Lib(V::LibType),
  /// `readonly T[]`: an array the program reads but does not change (lib.dom's `ReadonlyArray<T>`). An element that
  /// is a union, a function or itself a readonly array prints in parentheses, `readonly (A | B)[]`. Appended last.
  ReadonlyArrayOf(std::boxed::Box<TsType<V>>),
  /// A checked generic DOM annotation.
  DomOf(crate::domain::ts_module::dom_generic::DomGeneric<V>),
  /// `chrome.runtime.Port`: a type reached through a namespace the program does not declare (an ambient one, such as
  /// `@types/chrome`'s), by its checked qualified name (`qualified_type_name::QualifiedTypeName`). Appended last.
  Qualified(crate::domain::ts_module::qualified_type_name::QualifiedTypeName),
  /// `never`: the type no value has. As a rest's element (`(...args: never[]) => unknown`) it is the parameter type
  /// every function is assignable to. Appended last (G24).
  Never,
  /// `(name: T, …, ...rest: E[]) => R`, a function type whose last parameter is a rest. It holds the rest's ELEMENT
  /// type `E`, and the printer writes `E[]`, so a rest of any other type cannot be built. It prints through the
  /// same code as `FunctionOf`, and is grouped wherever that is: as a union member, as an array element and as a
  /// return annotation. Appended last (G25).
  FunctionWithRest {
    /// The parameters before the rest, each a name and its type.
    params: std::vec::Vec<(crate::domain::js_literal::js_ident::JsIdent, TsType<V>)>,
    /// The rest parameter: its name and its ELEMENT type (`E` of `...name: E[]`).
    rest: (
      crate::domain::js_literal::js_ident::JsIdent,
      std::boxed::Box<TsType<V>>,
    ),
    /// What the function returns.
    returns: std::boxed::Box<TsType<V>>,
  },
  /// `import('specifier').Name`: a type a module exports, named where it is used, with no import declaration, so a
  /// script that cannot import (a classic script) can still name it. The specifier prints as a string literal through
  /// the one encoder, and `Name` is the name the module exports the type under. A shared decode aliases each ts-rs type
  /// with one at the top of every script but `Script::module_iife`'s (`type Page = import('./bindings/Page').Page;`).
  /// It binds as tightly as a bare name, so it is never grouped. Appended last.
  Import {
    /// The module's specifier.
    specifier: std::string::String,
    /// The name the module exports the type under.
    name: crate::domain::js_literal::js_ident::JsIdent,
  },
  /// `typeof globalThis`: the type of the ambient global object (`GlobalThis`). The script's root frame declares
  /// `globalThis`, so no declaration of the script's own can stand for it. Appended last.
  TypeofGlobalThis,
  /// `typeof C`: the type of the DOM class `C`'s constructor object, the value a class read gives (`ClassOf<C>`), named
  /// by the interface's one table. The door that writes it holds `C`'s name, as a class read does (the owner's ruling
  /// "Reserve read class names"), so no declaration of the script's own can stand for it. Appended last.
  TypeofClass(V::Interface),
}

impl TsType {
  /// The union of two types.
  pub fn union(left: TsType, right: TsType) -> TsType {
    TsType::Union(std::boxed::Box::new(left), std::boxed::Box::new(right))
  }

  /// `self | null`, the type of a DOM lookup that may find nothing.
  ///
  /// ```
  /// let video = typewright::domain::ts_module::types::TsType::Dom(
  ///   typewright::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
  /// );
  /// std::assert_eq!(
  ///   video.clone().or_null(),
  ///   typewright::domain::ts_module::types::TsType::union(
  ///     video,
  ///     typewright::domain::ts_module::types::TsType::Null,
  ///   )
  /// );
  /// ```
  pub fn or_null(self) -> TsType {
    TsType::union(self, TsType::Null)
  }

  /// `element[]`.
  pub fn array(element: TsType) -> TsType {
    TsType::ArrayOf(std::boxed::Box::new(element))
  }

  /// `Promise<value>`.
  pub fn promise(value: TsType) -> TsType {
    TsType::PromiseOf(std::boxed::Box::new(value))
  }

  /// `Record<string, value>`.
  pub fn record(value: TsType) -> TsType {
    TsType::RecordOf(std::boxed::Box::new(value))
  }

  /// `(name: T, …) => returns`.
  pub fn function(
    params: std::vec::Vec<(crate::domain::js_literal::js_ident::JsIdent, TsType)>,
    returns: TsType,
  ) -> TsType {
    TsType::FunctionOf {
      params,
      returns: std::boxed::Box::new(returns),
    }
  }

  /// `{ members }`.
  pub fn object(
    members: std::vec::Vec<crate::domain::ts_module::type_member::TypeMember>,
  ) -> TsType {
    TsType::ObjectOf(members)
  }

  /// `NodeListOf<of>`.
  pub fn node_list(of: crate::domain::ts_module::node_interface::NodeInterface) -> TsType {
    TsType::NodeListOf(of)
  }

  /// `readonly element[]`.
  pub fn readonly_array(element: TsType) -> TsType {
    TsType::ReadonlyArrayOf(std::boxed::Box::new(element))
  }
  /// Checks a DOM collection and preserves the original spelling tree for class node lists.
  pub fn dom_of(
    name: crate::domain::ts_module::lib_generic::LibGeneric,
    arguments: std::vec::Vec<Self>,
  ) -> Result<Self, crate::error::print_error::PrintError> {
    if let (crate::domain::ts_module::lib_generic::LibGeneric::NodeListOf, [Self::Dom(class)]) =
      (name, arguments.as_slice())
    {
      return crate::domain::ts_module::node_interface::NodeInterface::new(*class)
        .map(Self::NodeListOf);
    }
    crate::domain::ts_module::dom_generic::DomGeneric::new(name, arguments).map(Self::DomOf)
  }

  /// `(name: T, …, ...rest: E[]) => returns`, where `rest` is the rest's name and its ELEMENT type `E`.
  ///
  /// ```
  /// let args = typewright::domain::js_literal::js_ident::JsIdent::new("args").unwrap();
  /// let ty = typewright::domain::ts_module::types::TsType::function_with_rest(
  ///   std::vec::Vec::new(),
  ///   (args.clone(), typewright::domain::ts_module::types::TsType::Never),
  ///   typewright::domain::ts_module::types::TsType::Unknown,
  /// );
  /// std::assert_eq!(
  ///   ty,
  ///   typewright::domain::ts_module::types::TsType::FunctionWithRest {
  ///     params: std::vec::Vec::new(),
  ///     rest: (
  ///       args,
  ///       std::boxed::Box::new(typewright::domain::ts_module::types::TsType::Never)
  ///     ),
  ///     returns: std::boxed::Box::new(typewright::domain::ts_module::types::TsType::Unknown),
  ///   }
  /// );
  /// ```
  pub fn function_with_rest(
    params: std::vec::Vec<(crate::domain::js_literal::js_ident::JsIdent, TsType)>,
    rest: (crate::domain::js_literal::js_ident::JsIdent, TsType),
    returns: TsType,
  ) -> TsType {
    TsType::FunctionWithRest {
      params,
      rest: (rest.0, std::boxed::Box::new(rest.1)),
      returns: std::boxed::Box::new(returns),
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn or_null_is_the_union_with_null_on_the_right() {
    // Test: the builder's shape.
    // Justification: `T | null` is the type of every DOM lookup; it must be one value, not two.
    let element =
      super::TsType::Dom(crate::domain::ts_module::dom_interface::DomInterface::HtmlElement);
    std::assert_eq!(
      super::TsType::or_null(element.clone()),
      super::TsType::Union(
        std::boxed::Box::new(element),
        std::boxed::Box::new(super::TsType::Null)
      )
    );
  }

  #[test]
  fn readonly_array_boxes_its_element_and_is_not_the_mutable_array() {
    // Test: `readonly_array(string)` is `ReadonlyArrayOf(string)`, and it differs from `array(string)`.
    // Justification: a readonly array is another type than the mutable one (the owner's ruling "New TsReadonlyArray<T>");
    // a builder that gave `ArrayOf` would print `string[]`, which lets a program push to it.
    let readonly = super::TsType::readonly_array(super::TsType::String);
    std::assert_eq!(
      readonly,
      super::TsType::ReadonlyArrayOf(std::boxed::Box::new(super::TsType::String))
    );
    std::assert_ne!(readonly, super::TsType::array(super::TsType::String));
  }

  #[test]
  fn class_node_lists_fold_to_the_existing_tree() {
    // Test: the builder folds a label class, refuses a response, and delegates all other shapes to DomGeneric.
    // Justification: a class node list already has an injective spelling and remains equal to the original model value.
    type Class = crate::domain::ts_module::dom_interface::DomInterface;
    let class = Class::Lib(crate::domain::ts_module::lib_class::LibClass::HtmlLabelElement);
    let head = crate::domain::ts_module::lib_generic::LibGeneric::NodeListOf;
    assert_eq!(
      super::TsType::dom_of(head, vec![super::TsType::Dom(class)]),
      Ok(super::TsType::node_list(
        crate::domain::ts_module::node_interface::NodeInterface::new(class).unwrap()
      ))
    );
    assert_eq!(
      super::TsType::dom_of(head, vec![super::TsType::Dom(Class::Response)]),
      Err(crate::error::print_error::PrintError::NotANode {
        interface: Class::Response
      })
    );
  }
}

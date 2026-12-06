//! Why the printer refused a value: the printer area's closed refusal set.
//!
//! The object-key rule: a `__proto__` key, which an object literal turns into a prototype assignment
//! instead of a property. Its one producer is
//! `domain::js_literal::property_key::check_property_key`, the one place `object_body` and M1A's
//! object-literal node call. M1A and M1B append their own printer refusals LAST-POSITION
//! (the design book ch15 §172).
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. Three comment refusals; no `Other`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): LAST-POSITION `ProtoKey` (`object_body`).
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): `ProtoKey`'s one producer is
//!   `property_key::check_property_key` (the rule moved out of `object_body`); docs only.
//! - 2026-10-24T19:20:00Z @AI(typewright-v1 P1): LAST-POSITION `ForeignContentScript` (`TrustedHtml::constant`).
//! - 2026-10-25T01:10:00Z @AI(typewright-v1 P1): `ForeignContentScript { foreign, script }` became
//!   `ScriptInTrustedHtml { script }` (the owner's ruling D1: every `<script` start is refused, so there is no
//!   foreign offset). Never pushed, so no consumer exists. Its message test changed with it (the owner's per-edit
//!   permission).
//! - 2026-11-15T04:55:00Z @AI(typewright-v1 TW-11 S1, L13): `JsonNumberNotExact` and `JsonTooDeep`, appended last, both produced by `json_expr`.
//! - 2026-11-15T07:10:00Z @AI(typewright-v1 plan phase 9, the owner's card 2026-11-15 "Delete after a census"): `CommentLineTerminator`, `CommentCloser` and `CommentScriptDataHazard` are DELETED with their one message test. Nothing ever produced them: they were chartered for a comment that refuses, and the comment encoder (`js_literal::encode_comment`) neutralises the same three things and never refuses. Census before the delete: no hit outside this file in this repository, the OS tree's crates, vendor and snapps, or the a consumer and Strataform checkouts. The crate is unpublished.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): `ReservedClassMember` and `SuperCallMismatch` and `DuplicateClassMember`, appended last, all three produced by `class_decl::ClassDecl::new`.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): `NotANode`, appended last, produced by `node_interface::NodeInterface::new`.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types): `ReservedTypeName` and `NoTypeArguments`, appended last, produced by `type_name::TypeName::new` and `generic_type::GenericType::new`.
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): `NotAPattern`, `TrailingHole` and `DuplicateBinding`, appended last, produced by `destructuring::Destructuring::new`.
//! - 2026-11-19T03:57:44Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `DuplicateTypeMember`, appended LAST: two members of an interface with one name.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing, SEC-4, on the owner's ruling "One reductive landing first"): `ScriptInTrustedHtml`'s doc no longer says the check never accepts markup that is not inert. It never accepts markup whose own parse creates a script element, and markup that runs code another way is accepted (the LIMITS in `html_sink`). Docs only; the message and its test are unchanged.
//! - 2026-11-28T22:21:02Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): return the repeated pattern name in either validated form.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): name the four checked DOM generic refusals.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Why the printer refused to print a value.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum PrintError {
  /// An object-literal entry's key was exactly `__proto__`. Written as a non-computed key (a string
  /// literal or an identifier alike) it sets the new object's prototype instead of creating an own
  /// property, so the entry is silently lost, and a second such key is an early SyntaxError
  /// (ECMA-262 Object Initializer; Boa 0.21.1 refuses it in
  /// `parser/expression/primary/object_initializer/mod.rs`). Returned only by
  /// `domain::js_literal::property_key::check_property_key`, the one place M1A's object-literal
  /// node calls.
  #[error(
    "object entry {entry} has the key `__proto__`, which sets the prototype instead of creating a \
     property: rename the key"
  )]
  ProtoKey {
    /// The index of the refused entry in the slice.
    entry: usize,
  },
  /// A trusted HTML constant has a `<script` start. The check cannot see the receiver, and inside foreign
  /// content (an `svg` or `math` element, or a fragment parsed as the children of one) a script element runs
  /// and entities decode, so the encoder's escapes do not hold there (the design book ch15 §527:118). The check
  /// is a deliberate OVER-approximation (it refuses a script written for an HTML receiver too), so it may
  /// refuse markup that is in fact inert, and never accepts markup whose own parse creates a script element.
  /// Markup that runs code another way is accepted (the LIMITS in `domain::ts_module::html_sink`). Returned
  /// only by `domain::ts_module::html_sink::TrustedHtml::constant`.
  #[error(
    "trusted HTML has a `<script` at byte {script}: the receiver is not known, and a script inside \
     foreign content (`<svg`, `<math`) is not covered by the encoder's escapes; build the markup \
     without it"
  )]
  ScriptInTrustedHtml {
    /// The byte offset of the first `<script` start.
    script: usize,
  },
  /// A JSON integer cannot be held by a JavaScript number without changing value (it is beyond what an
  /// `f64` represents exactly). Returned only by `domain::ts_module::json_expr::json_expr`. Appended last
  /// (TW-11 L13).
  #[error(
    "the JSON number {digits} cannot be a JavaScript number without changing value: pass it as a string, \
     or keep it within what an f64 holds exactly"
  )]
  JsonNumberNotExact {
    /// The integer, as JSON spelled it.
    digits: std::string::String,
  },
  /// A JSON value nests deeper than the converter walks. Returned only by
  /// `domain::ts_module::json_expr::json_expr`. Appended last (TW-11 L13).
  #[error("the JSON value nests deeper than {limit} levels, the bound the converter walks")]
  JsonTooDeep {
    /// The bound, `json_expr::JSON_DEPTH_LIMIT`.
    limit: usize,
  },
  /// A class member that the language reads as something else, or refuses: a field or method named
  /// `constructor`, or a static field or method named `prototype`. Returned only by
  /// `domain::ts_module::class_decl::ClassDecl::new`. Appended last (TW-11 L8).
  #[error("a class member may not be named `{name}` here: rename it")]
  ReservedClassMember {
    /// The refused name.
    name: std::string::String,
  },
  /// A class constructor that calls `super(…)` in a class that extends nothing (a SyntaxError), or does not
  /// in one that extends another (a ReferenceError at the first `new`). Returned only by
  /// `domain::ts_module::class_decl::ClassDecl::new`. Appended last (TW-11 L8).
  #[error(
    "a class constructor must call super(…) exactly when its class extends another (this class {})",
    if *derived { "extends one, and the constructor has no super call" } else { "extends none, and the constructor has a super call" }
  )]
  SuperCallMismatch {
    /// Whether the class extends another.
    derived: bool,
  },
  /// Two members of a class with one name and one placement: two instance members (fields and methods
  /// together), or two static ones. TypeScript refuses the class (a duplicate identifier); JavaScript keeps the
  /// later member and drops the earlier one without a word. Returned only by
  /// `domain::ts_module::class_decl::ClassDecl::new`. Appended last (TW-11 L8).
  #[error("a class has two {} members named `{name}`: rename one", if *is_static { "static" } else { "instance" })]
  DuplicateClassMember {
    /// The repeated name.
    name: std::string::String,
    /// Whether the two are static members.
    is_static: bool,
  },
  /// A DOM interface that is not a `Node` was given as what a `NodeListOf<T>` holds, which TypeScript refuses
  /// (`NodeListOf<TNode extends Node>`). Returned only by
  /// `domain::ts_module::node_interface::NodeInterface::new`. Appended last (TW-11 L10).
  #[error("`{}` is not a Node, so a NodeListOf cannot hold it", .interface.text())]
  NotANode {
    /// The refused interface.
    interface: crate::domain::ts_module::dom_interface::DomInterface,
  },
  /// A type name that another variant already spells, or that TypeScript reads as something other than a type
  /// reference: a predefined type keyword, a type operator, a DOM interface's spelling, or one of the generics
  /// the model spells with its own variant. Returned only by `domain::ts_module::type_name::TypeName::new`.
  /// Appended last (TW-11 L10), as the one below.
  #[error(
    "`{name}` cannot be a type name: it is a keyword type, a type operator, a DOM interface or a generic that \
     has its own variant; use that variant"
  )]
  ReservedTypeName {
    /// The refused name.
    name: crate::domain::js_literal::js_ident::JsIdent,
  },
  /// A generic type with no type argument, which prints `Name<>` and does not parse. Returned only by
  /// `domain::ts_module::generic_type::GenericType::new`.
  #[error("the generic type `{}` has no type argument: a type with none is a named type", .name.ident())]
  NoTypeArguments {
    /// The type's name.
    name: crate::domain::ts_module::type_name::TypeName,
  },
  /// A destructuring built around a bare name, which is a plain `const` or `let`. Returned only by
  /// `domain::ts_module::destructuring::Destructuring::new`. Appended last (TW-11 L8), as the two below.
  #[error(
    "a destructuring needs an object or an array pattern: a single name is a plain `const` or `let`"
  )]
  NotAPattern,
  /// An array pattern whose last element is a hole and which has no rest: it prints a trailing comma and binds
  /// nothing. Returned only by `Destructuring::new`.
  #[error(
    "an array pattern ends in a hole, which prints as a trailing comma and binds nothing: drop the hole or end \
     the pattern with a rest"
  )]
  TrailingHole,
  /// A name bound twice in one destructuring, an early SyntaxError in a `const` or `let`. Returned only by
  /// `Destructuring::new`, naming the second binding.
  #[error(
    "`{name}` is bound twice in one pattern, which a `const` or `let` refuses: rename one of them"
  )]
  DuplicateBinding {
    /// The repeated name.
    name: crate::domain::js_literal::name::Name,
  },
  /// Two members of an interface with one name. TypeScript refuses the interface (a duplicate identifier,
  /// TS2300). Returned only by `domain::ts_module::interface_decl::InterfaceDecl::new`. Appended last.
  #[error("an interface has two members named `{name}`: rename one")]
  DuplicateTypeMember {
    /// The repeated name.
    name: std::string::String,
  },
  /// The collection takes one argument.
  #[error("`{}` requires one type argument, received {count}", .name.text())]
  DomArgumentCount {
    /// The generic name.
    name: crate::domain::ts_module::lib_generic::LibGeneric,
    /// The supplied count.
    count: usize,
  },
  /// The element does not satisfy the collection bound.
  #[error("the type argument is outside the bound of `{}`", .name.text())]
  DomArgumentBound {
    /// The generic name.
    name: crate::domain::ts_module::lib_generic::LibGeneric,
  },
  /// A node class already has a list spelling.
  #[error("use the node-list tree for `{}` of a node class", .name.text())]
  DomClassNodeList {
    /// The generic name.
    name: crate::domain::ts_module::lib_generic::LibGeneric,
  },
  /// This DOM generic has no checked construction rule.
  #[error("`{}` has no checked generic rule", .name.text())]
  UnmodelledDomGeneric {
    /// The generic name.
    name: crate::domain::ts_module::lib_generic::LibGeneric,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_proto_key_refusal_names_the_entry_and_the_key() {
    // Test: the message carries the entry index and the refused key.
    // Justification: the caller must find which of its entries to rename.
    let refusal = super::PrintError::ProtoKey { entry: 2 };
    let message = refusal.to_string();
    std::assert!(message.contains("entry 2"));
    std::assert!(message.contains("`__proto__`"));
  }

  #[test]
  fn the_script_refusal_names_the_offset_and_the_two_foreign_tags() {
    // Test: the message carries the byte offset and spells the tags as they appear in markup.
    // Justification: a caller must find the script to move, and see WHY a script is refused although it is
    // not inside an svg in the markup (the foreign tags it may meet at the receiver).
    let refusal = super::PrintError::ScriptInTrustedHtml { script: 11 };
    let message = refusal.to_string();
    std::assert!(message.contains("byte 11"));
    std::assert!(message.contains("`<script`"));
    std::assert!(message.contains("`<svg`") && message.contains("`<math`"));
  }
}

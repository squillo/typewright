//! `LibType`: a TypeScript type as the vendored file writes it, structured, never a string.
//!
//! Each variant is a construct the two vendored files use; a construct neither uses is refused by `lower_type` as
//! `DomGenError::Unrepresented`, naming its line. Parentheses are syntax, not a type, so they are not kept. A
//! union keeps the file's order; `normalize_type` gives the order-free form the agreement check compares.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A TypeScript type.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LibType {
  /// `string`, `null`, `void`, ...
  Keyword(crate::keyword::Keyword),
  /// `"click"`, `1`, `true`.
  Literal(crate::literal::Literal),
  /// A named type with its type arguments: `Element`, `Promise<void>`, `WebAssembly.Module`.
  Reference {
    /// The name, a qualified name joined with `.`.
    name: std::string::String,
    /// The type arguments, in order.
    arguments: std::vec::Vec<LibType>,
  },
  /// `T[]`.
  Array(std::boxed::Box<LibType>),
  /// `[A, B]`.
  Tuple(std::vec::Vec<LibType>),
  /// `A | B`, in the file's order.
  Union(std::vec::Vec<LibType>),
  /// `A & B`, in the file's order.
  Intersection(std::vec::Vec<LibType>),
  /// `(a: A) => R`.
  Function(std::boxed::Box<crate::signature::Signature>),
  /// `{ a: A; m(): R }`, an object type literal.
  Object(std::vec::Vec<crate::member::Member>),
  /// `keyof T`.
  Keyof(std::boxed::Box<LibType>),
  /// `T[K]`.
  Indexed {
    /// `T`.
    object: std::boxed::Box<LibType>,
    /// `K`.
    index: std::boxed::Box<LibType>,
  },
  /// `typeof x`, by the (qualified) name queried.
  TypeOf(std::string::String),
  /// `` `${string}-${string}` ``: the literal texts around each type, in order (one more text than types).
  Template {
    /// The literal texts, as written.
    texts: std::vec::Vec<std::string::String>,
    /// The types between them.
    types: std::vec::Vec<LibType>,
  },
  /// `this is T`, a return type that narrows the receiver (`Element.matches`).
  ThisIs(std::boxed::Box<LibType>),
  /// `C extends E ? T : F`.
  Conditional {
    /// `C`.
    check: std::boxed::Box<LibType>,
    /// `E`.
    extends: std::boxed::Box<LibType>,
    /// `T`.
    then: std::boxed::Box<LibType>,
    /// `F`.
    otherwise: std::boxed::Box<LibType>,
  },
}

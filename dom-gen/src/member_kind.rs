//! `MemberKind`: what a member is, with its type.
//!
//! A constant is a `readonly`, non-optional property whose type is a numeric literal (`readonly ELEMENT_NODE: 1`):
//! the file's WebIDL constants. Any other literal-typed property (`readonly kind: "file"`) is a property.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What a member is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MemberKind {
  /// `readonly name: T` (`name?:` when `optional`).
  ReadonlyProperty {
    /// The property's type.
    ty: crate::lib_type::LibType,
    /// `name?:`.
    optional: bool,
  },
  /// `name: T` (`name?:` when `optional`).
  WritableProperty {
    /// The property's type.
    ty: crate::lib_type::LibType,
    /// `name?:`.
    optional: bool,
  },
  /// `readonly NAME: 1`.
  Constant {
    /// The constant's value.
    value: crate::literal::Literal,
  },
  /// `get name(): T`.
  Getter {
    /// The type read.
    ty: crate::lib_type::LibType,
  },
  /// `set name(value: T)`.
  Setter {
    /// The one parameter, whose type is what may be written.
    parameter: crate::parameter::Parameter,
  },
  /// `name(...): R` (`name?(...)` when `optional`).
  Method {
    /// The signature.
    signature: crate::signature::Signature,
    /// `name?(`.
    optional: bool,
  },
  /// `new (...): T`.
  Constructor {
    /// The construct signature.
    signature: crate::signature::Signature,
  },
  /// `(...): R`, a call signature.
  Call {
    /// The call signature.
    signature: crate::signature::Signature,
  },
  /// `[key: K]: V`.
  Index {
    /// The key parameter.
    key: crate::parameter::Parameter,
    /// The value type.
    value: crate::lib_type::LibType,
    /// `readonly [key: K]: V`.
    readonly: bool,
  },
}

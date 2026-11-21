//! `Declarations`: the typed model of every top-level declaration of a file (or of a namespace's body).
//!
//! Each kind is keyed by name, so a lookup is a map read and the order is the same on every run.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// Every declaration of one file or namespace body, by kind and name.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Declarations {
  /// The interfaces, each with its re-openings folded in.
  pub interfaces: std::collections::BTreeMap<std::string::String, crate::interface::Interface>,
  /// `declare var X: { ... }`.
  pub constructors:
    std::collections::BTreeMap<std::string::String, crate::constructor_object::ConstructorObject>,
  /// `declare var X: typeof Y`.
  pub typeof_aliases:
    std::collections::BTreeMap<std::string::String, crate::typeof_alias::TypeofAlias>,
  /// Every other `declare var` and `declare const`.
  pub globals: std::collections::BTreeMap<std::string::String, crate::global_value::GlobalValue>,
  /// `declare function`, overloads grouped by name.
  pub functions: std::collections::BTreeMap<std::string::String, crate::function::Function>,
  /// `declare namespace`.
  pub namespaces: std::collections::BTreeMap<std::string::String, crate::namespace::Namespace>,
  /// `type X = ...`.
  pub type_aliases: std::collections::BTreeMap<std::string::String, crate::type_alias::TypeAlias>,
}

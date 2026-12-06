//! `LibTables`: the two generated tables, as the owner's ruling "Two tables" splits the lib names.
//!
//! `classes` are the names with a global class (a constructor object of the same name), which `DomInterface::Lib`
//! holds and an `instanceof` may read; `types` are every other name (an interface with no constructor object, or a
//! type alias), which only `TsType::Lib` holds. `generics` are the names that need a type argument (a type parameter
//! with no default, such as `NodeListOf<TNode>`): printed bare they would not type-check, so neither table holds
//! them, and only `TypeName`'s refusal reads them until a generic variant spells them with their arguments. No name
//! is in two tables.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The lib names, split by whether each has a global class, each table in ledger order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibTables {
  /// The names with a global class.
  pub classes: std::vec::Vec<crate::lib_entry::LibEntry>,
  /// Every other name that needs no type argument.
  pub types: std::vec::Vec<crate::lib_entry::LibEntry>,
  /// The names that need a type argument.
  pub generics: std::vec::Vec<crate::lib_entry::LibEntry>,
}

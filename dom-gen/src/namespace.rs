//! `Namespace`: `declare namespace N { ... }`, whose body is modelled like the file's top level.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A namespace.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Namespace {
  /// Its name.
  pub name: std::string::String,
  /// What it declares.
  pub declarations: crate::declarations::Declarations,
  /// The 1-based line of the declaration.
  pub line: u32,
}

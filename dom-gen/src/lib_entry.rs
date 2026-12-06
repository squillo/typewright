//! `LibEntry`: one generated variant of `LibClass` or `LibType`.
//!
//! A lib.dom type name with the facts the generated table answers for it.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through lib entry.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One lib.dom type name, as a generated table writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibEntry {
  /// The Rust variant name (the type name with its acronym runs folded, `fold_type_name`).
  pub variant: std::string::String,
  /// The TypeScript spelling.
  pub text: std::string::String,
  /// Whether lib.webworker.d.ts has it too: the same constructor object for a class, the same type name otherwise.
  pub in_worker: bool,
  /// Whether it is `Node` or extends `Node`.
  pub is_node: bool,
  /// Whether it is or extends Element.
  pub is_element: bool,
}

//! `HandDomInterface`: one variant of the core's `DomInterface` and its facts.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-25T23:24:18Z @AI(typewright-v1 TW-7 step (e), on the owner's rulings "Admit in_worker names" and "Re-pin both"): `in_worker`, appended last: what `DomInterface::in_worker` answers, if the fn exists.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through hand dom interface.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A `DomInterface` variant with what its const fns answer for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandDomInterface {
  /// The variant's name.
  pub variant: std::string::String,
  /// What `text` spells it as.
  pub text: std::string::String,
  /// What `is_node` answers.
  pub is_node: bool,
  /// What `has_class` answers, if `DomInterface` has that fn.
  pub has_class: std::option::Option<bool>,
  /// What `in_worker` answers, if `DomInterface` has that fn.
  pub in_worker: std::option::Option<bool>,
  /// The hand element fact, when declared.
  pub is_element: std::option::Option<bool>,
}

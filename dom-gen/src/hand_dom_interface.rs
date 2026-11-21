//! `HandDomInterface`: one variant of the core's `DomInterface` and its facts.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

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
}

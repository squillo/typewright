//! `Trailing`: the optional and rest parameters a generated call takes after its required ones, and those it does
//! not take yet.
//!
//! Revision History
//! - 2026-11-25T03:53:57Z @AI(PRD-875-EXT TW-7 (c) optional and rest arguments, on Scott's rulings "Given or None" and "Stop at first unmapped"): NEW.

/// The optional parameters, in order, the rest parameter, and those left out; a call with none has the default.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Trailing {
  /// Each optional parameter's Rust name and type, in order.
  pub optional: std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
  /// The rest parameter's Rust name and its element type (`T` for `...name: T[]`).
  pub rest: std::option::Option<(std::string::String, crate::mapped_type::MappedType)>,
  /// The trailing parameters the call does not take yet, from the first whose type does not map, each as its doc
  /// writes it (`name?`, `...name`).
  pub waiting: std::vec::Vec<std::string::String>,
}

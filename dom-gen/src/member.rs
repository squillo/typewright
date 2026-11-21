//! `Member`: one member of an interface, an object type or a constructor object.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// A member: its key, its kind (which carries its type), and its 1-based line.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Member {
  /// The member's key.
  pub key: crate::member_key::MemberKey,
  /// What the member is.
  pub kind: crate::member_kind::MemberKind,
  /// The 1-based line it is declared on.
  pub line: u32,
}

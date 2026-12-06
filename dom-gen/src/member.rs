//! `Member`: one member of an interface, an object type or a constructor object.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

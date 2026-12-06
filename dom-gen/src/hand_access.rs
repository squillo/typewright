//! `HandAccess`: how a hand member reaches its lib member.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `Ex` or `Block` primitive a hand member's body ends in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandAccess {
  /// `self.call_method("name", ...)`.
  Call,
  /// `self.read_member("name")`.
  Read,
  /// `block.assign_member(self, "name", value)`.
  Write,
}

impl HandAccess {
  /// The access as the agreement check reports it.
  pub const fn text(self) -> &'static str {
    match self {
      HandAccess::Call => "call",
      HandAccess::Read => "read",
      HandAccess::Write => "write",
    }
  }
}

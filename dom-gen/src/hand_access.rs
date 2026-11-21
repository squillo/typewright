//! `HandAccess`: how a hand member reaches its lib member.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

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

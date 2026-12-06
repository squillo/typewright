//! `HandMember`: one hand-written method on a marker's `Ex`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A method of an `impl Ex<'s, Marker>` (or `impl<I: Extends<Marker>> Ex<'s, I>`) block in `src/rust`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandMember {
  /// The Rust name of the marker the impl is for.
  pub owner: std::string::String,
  /// The lib interface that marker names.
  pub receiver: std::string::String,
  /// The method's name.
  pub rust_name: std::string::String,
  /// The member name its body passes as a string.
  pub dom_name: std::string::String,
  /// How the body reaches it.
  pub access: crate::hand_access::HandAccess,
  /// The `T` of each `&Ex<'s, T>` it takes (a write's value; not its `block`).
  pub parameters: std::vec::Vec<crate::hand_type::HandType>,
  /// The `T` of the `Ex<'s, T>` it returns, or nothing for a write.
  pub returns: std::option::Option<crate::hand_type::HandType>,
  /// The file it is in.
  pub file: std::string::String,
}

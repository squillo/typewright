//! `DeclId`: the identity of one declaration (or one narrowing of it) inside a typed script.
//!
//! A name is not an identity: two sibling closures may both declare `target`, and a handle from the
//! first must never be accepted in the second just because the printed name matches. Every handle
//! therefore carries the `DeclId` of the declaration it reads, and a statement is accepted only when
//! each id it uses is declared in a scope that is still open. Only the scope allocates ids, so the
//! constructor is crate-private.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The identity of one declaration, or of one narrowing of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeclId(u32);

impl DeclId {
  /// An id from its raw counter value; only the scope calls this.
  pub(crate) fn new(raw: u32) -> DeclId {
    DeclId(raw)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn ids_compare_by_their_counter() {
    // Test: equal counters are equal ids and different counters are different ids.
    // Justification: scope membership is decided by id equality.
    std::assert_eq!(super::DeclId::new(3), super::DeclId::new(3));
    std::assert_ne!(super::DeclId::new(3), super::DeclId::new(4));
  }
}

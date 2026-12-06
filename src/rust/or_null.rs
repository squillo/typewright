//! `Ex::or_null`: a non-null value as its nullable type, for a parameter declared `T | null`.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, T: crate::rust::non_null::NonNull> crate::rust::ex::Ex<'s, T> {
  /// The same value as a `T | null`. Nothing is printed: a `T` is a `T | null`.
  pub fn or_null(&self) -> crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<T>> {
    crate::rust::ex::Ex::from_parts(self.expr().clone(), self.refs().to_vec())
  }
}

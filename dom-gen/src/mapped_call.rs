//! `MappedCall`: a call as `map_call` gives it: its required parameters, each Rust name with its type, the type it
//! gives, and its trailing parameters.
//!
//! Revision History
//! - 2026-11-25T18:23:38Z @AI(typewright-v1 TW-7 (c) class reads): NEW: `map_call`'s result, named so that its signature is one clippy's `type_complexity` accepts.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A call's required parameters (each Rust name with its type), the type it returns and its trailing parameters.
pub type MappedCall = (
  std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
  crate::mapped_type::MappedType,
  crate::trailing::Trailing,
);

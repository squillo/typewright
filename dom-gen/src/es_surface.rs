//! `EsSurface`: what the ES agreement check reads from the hand ES markers beyond the `HandSurface` they share with
//! the DOM's.
//!
//! Revision History
//! - 2026-12-24T21:17:01Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.

/// The hand ES markers' spellings and constructors.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EsSurface {
  /// The name each marker's `spelling` gives a `TsType::Named` type, by the marker's Rust name; a marker spelled any
  /// other way is not in it.
  pub spellings: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// The constructors, in source order.
  pub constructors: std::vec::Vec<crate::hand_constructor::HandConstructor>,
}

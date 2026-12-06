//! Generic interfaces for which the model checks the element bound.
//!
//! Revision History
//! - 2026-11-29T19:21:47Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The collection heads in declaration-name order.
pub fn generic_marker_names(
  dom: &crate::declarations::Declarations,
) -> std::vec::Vec<std::string::String> {
  dom
    .interfaces
    .values()
    .filter(|interface| crate::collection::Collection::from_interface(interface).is_some())
    .map(|interface| interface.name.clone())
    .collect()
}

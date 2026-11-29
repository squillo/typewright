//! Generic interfaces for which the model checks the element bound.
//!
//! Revision History
//! - 2026-11-29T19:21:47Z @AI(PRD-875-EXT TW-7 collections, on Scott's ruling "One tree, checked"): NEW.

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

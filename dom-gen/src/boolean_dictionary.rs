//! Named dictionary arms of boolean unions in the vendored declarations.
//!
//! Revision History
//! - 2026-11-29T03:00:49Z @AI(PRD-875-EXT TW-7 general unions, on Scott's ruling "Structural name (Recommended)"): NEW.

/// The dictionary names for which the mapper and the generated subtype evidence agree.
pub(crate) fn boolean_dictionary(name: &str) -> bool {
  std::matches!(
    name,
    "AddEventListenerOptions"
      | "EventListenerOptions"
      | "ImportNodeOptions"
      | "ScrollIntoViewOptions"
      | "MediaTrackConstraints"
      | "ConstrainBooleanParameters"
  )
}

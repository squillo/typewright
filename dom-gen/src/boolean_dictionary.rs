//! Named dictionary arms of boolean unions in the vendored declarations.
//!
//! Revision History
//! - 2026-11-29T03:00:49Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

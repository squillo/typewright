//! Checked literal text for an accessible name or description.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "Also dynamic and ID refs"): Refuse the BOM whitespace recognized by the emitted string guard.
//! - 2026-12-03T21:35:39Z @AI(typewright-v1 accessible construction, on the owner's ruling "Right after the model (Recommended)"): Require a nonblank label when constructing a native button.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Nonblank display text, with its original spacing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonLabel(String);
impl ButtonLabel {
  /// Preserve the supplied label if it contains a non-whitespace character.
  pub fn new(label: &str) -> Option<Self> {
    if label.split('\u{feff}').all(|label| label.trim().is_empty()) {
      None
    } else {
      Some(Self(label.to_owned()))
    }
  }
  /// The original display text.
  pub fn text(&self) -> &str {
    &self.0
  }
}

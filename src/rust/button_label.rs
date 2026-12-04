//! Construct a detached, labelled native button.
//!
//! Revision History
//! - 2026-12-03T21:35:39Z @AI(PRD-875-EXT accessible construction, on Scott's ruling "Right after the model (Recommended)"): Require a nonblank label when constructing a native button.

/// Nonblank text for the visible label of a native button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonLabel(String);
impl ButtonLabel {
  /// Preserve the supplied label if it contains a non-whitespace character.
  pub fn new(label: &str) -> Option<Self> {
    if label.trim().is_empty() {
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

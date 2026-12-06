//! `Difference`: one mutant the two gate outputs do not agree on.
//!
//! Revision History
//! - 2026-10-28T10:10:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A mutant whose verdict class differs between two outputs, or which only one of them has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
  /// The mutant's label.
  pub label: std::string::String,
  /// Its class in the first output (`None` if absent there).
  pub first: std::option::Option<&'static str>,
  /// Its class in the second output (`None` if absent there).
  pub second: std::option::Option<&'static str>,
}

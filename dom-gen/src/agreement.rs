//! `Agreement`: what the agreement check compared, and every way it failed.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The facts compared and the disagreements found; the check passes when there are none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agreement {
  /// Every fact compared, in check order.
  pub findings: std::vec::Vec<crate::finding::Finding>,
  /// Every failure, in the order found.
  pub disagreements: std::vec::Vec<crate::disagreement::Disagreement>,
}

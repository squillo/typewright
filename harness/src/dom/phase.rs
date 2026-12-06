//! `Phase`: which part of a dispatch is running, and which listeners it runs.
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A dispatch phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
  /// Walking down the ancestors: only CAPTURING listeners run.
  Capture,
  /// At the target itself: capturing listeners first, then the rest.
  AtTarget,
  /// Walking back up the ancestors (events that bubble only): only NON-capturing listeners run.
  Bubble,
}

impl Phase {
  /// The `Event.eventPhase` number: 1 capture, 2 target, 3 bubble.
  pub const fn number(self) -> i32 {
    match self {
      Phase::Capture => 1,
      Phase::AtTarget => 2,
      Phase::Bubble => 3,
    }
  }
}

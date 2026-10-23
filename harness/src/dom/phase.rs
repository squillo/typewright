//! `Phase`: which part of a dispatch is running, and which listeners it runs.
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(PRD-875-EXT P1): NEW.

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

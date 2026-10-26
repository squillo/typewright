//! `CodePosition`: what kind of place an occurrence of a fragment sits in.
//!
//! Revision History
//! - 2026-10-26T04:55:00Z @AI(PRD-875-EXT P14 phase 1): NEW.

/// Where an occurrence falls, for deciding whether editing it can change anything a test runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodePosition {
  /// Ordinary code: editing it changes the program.
  Code,
  /// A line that is a `//` comment (including `///` and `//!`): editing it changes nothing the compiler sees.
  Comment,
  /// Below the file's first `mod tests {`: that is the test code, not the code under test.
  TestModule,
}

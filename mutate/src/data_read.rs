//! `DataRead`: one place a source file reads data that is not source.
//!
//! A tree hash over a judge's package files cannot see data a test is handed from outside (a corpus directory
//! named by an environment variable) or pulls in by macro from OUTSIDE the hashed files. Such reads must be
//! DECLARED for the gate (`Gate.reads`) or be inside the hash, so the key covers what they point at; `data_reads`
//! finds them in source text so a test can compare.
//!
//! Revision History
//! - 2026-10-28T00:30:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-10-28T01:15:00Z @AI(typewright-v1 P14 phase 3): `Include` carries the path it names (found by `parity_reads`: the orchestrator's own tests include recorded logs from `tests/logs`, which are INSIDE the hashed files and so already covered; only an include that leaves them is an undeclared input).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A data read found in source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataRead {
  /// An environment variable is read. The name is the literal's text; `<not a string literal>` and
  /// `<every variable>` mark a read whose name cannot be known from the source, which no declaration can match.
  Environment(std::string::String),
  /// A file is pulled in by an include macro.
  Include {
    /// The macro (`include_str!`, `include_bytes!` or `include!`).
    macro_name: std::string::String,
    /// The path literal, relative to the including file; `<not a string literal>` when it is built some other way.
    path: std::string::String,
  },
}

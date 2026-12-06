//! `MutateError`: everything that can go wrong while editing a file or running a command, as a value.
//!
//! These are failures of the TOOL, never verdicts about a mutant: a mutant that cannot be applied is
//! `Verdict::NotApplied`, one that crashes the judge is `Verdict::Crashed`. An error here means the run cannot be
//! trusted to continue, most of all `RestoreFailed`, which means a source file may still hold a mutation.
//!
//! Revision History
//! - 2026-10-26T08:30:00Z @AI(typewright-v1 P14 phase 2): NEW.
//! - 2026-10-27T23:25:00Z @AI(typewright-v1 P14 phase 3): `Refused`, for an input the tool will not guess about (a symlink in a hashed tree, an empty tree, an unwritable record).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A failure of the orchestrator itself.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum MutateError {
  /// A file could not be read.
  #[error("cannot read {path}: {reason}")]
  Read {
    /// The path.
    path: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// A file could not be written.
  #[error("cannot write {path}: {reason}")]
  Write {
    /// The path.
    path: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// A mutated file could not be put back exactly. THE ONE TO TAKE SERIOUSLY: the file may still be mutated.
  #[error(
    "{path} was NOT restored exactly ({reason}); its original bytes are kept in the journal and `recover` puts them back"
  )]
  RestoreFailed {
    /// The path.
    path: std::string::String,
    /// What was found.
    reason: std::string::String,
  },
  /// A command could not be started or waited for.
  #[error("cannot run `{command}`: {reason}")]
  Spawn {
    /// The command line.
    command: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// The tool refuses an input rather than guess: a symbolic link or an odd file in a hashed tree, a tree with no
  /// package files, a record it would not be able to read back.
  #[error("refused {path}: {reason}")]
  Refused {
    /// The path or the thing refused.
    path: std::string::String,
    /// Why.
    reason: std::string::String,
  },
  /// The recovery journal is unusable (a file missing, unreadable, or not a path).
  #[error("the journal at {path} is unusable: {reason}")]
  Journal {
    /// The journal directory or entry.
    path: std::string::String,
    /// Why.
    reason: std::string::String,
  },
}

//! `GateInputs`: everything a gate's verdicts depend on, gathered as data so the key is a pure function of it.
//!
//! A verdict is about one build configuration (SQUILLO_BOOK ch15 §329), so the key must cover every input of the
//! judge and nothing narrower. Each field is one kind of input, and `gate_base` hashes all of them.
//!
//! Revision History
//! - 2026-10-27T23:20:00Z @AI(PRD-875-EXT P14 phase 3): NEW.
//! - 2026-11-28T01:24:59Z @AI(PRD-875-EXT SPD-3, on Scott's ruling "Two-stage judge"): `first`, the judge's first stage, appended last.

/// The inputs of one gate's judge, already measured.
#[derive(Debug, Clone, Copy)]
pub struct GateInputs<'a> {
  /// For each cargo root the judge BUILDS: its name and the hash of its package files.
  pub roots: &'a [(std::string::String, crate::key::Key)],
  /// For each data directory the judge READS (the environment variables a gate declares in `reads`): the
  /// variable's name and the hash of what its directory holds. The value (a path) is machine-specific and is not
  /// part of the key; the content is.
  pub data: &'a [(std::string::String, crate::key::Key)],
  /// The hash of the orchestrator's own verdict-relevant source: a fix to the classifier must discard the kills the
  /// old one made.
  pub instrument: &'a crate::key::Key,
  /// The toolchain's own account of itself (`toolchain_identity`).
  pub toolchain: &'a str,
  /// The judge's cargo arguments, in order.
  pub flags: &'a [std::string::String],
  /// The environment that can change what the judge builds or runs, by value (`ambient_environment` plus any
  /// explicit variable that is not a data directory).
  pub environment: &'a [(std::string::String, std::string::String)],
  /// The judge's first stage (`Gate.first`), in order; empty for a judge with one stage. A first stage can settle a
  /// row on its own, so it is part of the question.
  pub first: &'a [std::string::String],
}

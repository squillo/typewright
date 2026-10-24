//! `OracleError`: every way the oracle can refuse a pair or a corpus.
//!
//! A refusal carries enough text to act on without re-running: oxc's own diagnostics for a parse or a
//! strip failure, and BOTH texts for a mismatch.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(PRD-875-EXT TW-5): NEW.
//! - 2026-10-23T22:45:00Z @AI(PRD-875-EXT P2): `DigestMismatch` and `DigestFormat`, for the digest check.

/// A refusal from the oracle.
#[derive(Debug, thiserror::Error)]
pub enum OracleError {
  /// A source text did not parse cleanly under its grammar.
  #[error("{language:?} did not parse cleanly:\n{diagnostics}")]
  Parse {
    /// Which projection was being parsed.
    language: crate::language::Language,
    /// oxc's diagnostics, one per line.
    diagnostics: std::string::String,
  },
  /// oxc's TypeScript strip reported an error.
  #[error("the TypeScript strip failed:\n{diagnostics}")]
  Transform {
    /// oxc's diagnostics, one per line.
    diagnostics: std::string::String,
  },
  /// The TypeScript, once oxc erased its types, is not the JavaScript the generator printed.
  #[error(
    "the erased TypeScript differs from the JavaScript\n--- erased TypeScript ---\n{erased}\n--- JavaScript ---\n{javascript}"
  )]
  Mismatch {
    /// The TypeScript after oxc's strip, printed by oxc.
    erased: std::string::String,
    /// The generator's JavaScript, parsed and printed by oxc.
    javascript: std::string::String,
  },
  /// The printed text parses to a different tree than the model it was printed from: oxc's structural
  /// digest of the text is not the generator's digest of the model. This is the printer-correctness
  /// failure the digest exists to catch (a precedence, ASI or token-boundary bug).
  #[error(
    "{language:?} parses to a different tree than the model it was printed from (first difference at byte {first_difference})\n--- the model ---\n{expected}\n--- oxc's parse of the printed text ---\n{found}"
  )]
  DigestMismatch {
    /// Which projection was compared.
    language: crate::language::Language,
    /// The generator's digest of its model.
    expected: std::string::String,
    /// oxc's digest of the printed text.
    found: std::string::String,
    /// The byte offset where the two first differ.
    first_difference: usize,
  },
  /// A digest file is not exactly `ts <digest>` then `js <digest>`.
  #[error("malformed digest file: {reason}")]
  DigestFormat {
    /// What is wrong with it.
    reason: std::string::String,
  },
  /// The corpus directory holds no pair at all. An empty corpus verifies nothing, so it is a failure.
  #[error("the corpus at {directory} holds no pairs")]
  EmptyCorpus {
    /// The directory that was read.
    directory: std::string::String,
  },
  /// A corpus entry is unreadable, unpaired, unlabelled or not a corpus file.
  #[error("{file}: {reason}")]
  Corpus {
    /// The path concerned.
    file: std::string::String,
    /// What is wrong with it.
    reason: std::string::String,
  },
  /// A refusal that happened inside one named pair.
  #[error("pair `{pair}`: {source}")]
  InPair {
    /// The pair's stem, `<name>.<kind>`.
    pair: std::string::String,
    /// The refusal.
    #[source]
    source: std::boxed::Box<OracleError>,
  },
}

//! `OracleError`: every way the oracle can refuse a pair or a corpus.
//!
//! A refusal carries enough text to act on without re-running: oxc's own diagnostics for a parse or a
//! strip failure, and BOTH texts for a mismatch.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-10-23T22:45:00Z @AI(typewright-v1 P2): `DigestMismatch` and `DigestFormat`, for the digest check.
//! - 2026-10-24T22:15:00Z @AI(typewright-v1 P1): LAST-POSITION `HtmlSinkForeignScript`, for the typed HTML
//!   sink check.
//! - 2026-10-25T01:30:00Z @AI(typewright-v1 P1): `HtmlSinkForeignScript` gains a LAST field `context` (the receiver the
//!   script was found in); it was added in this slice and never pushed. Its message text only gains words.
//! - 2026-11-16T02:00:00Z @AI(typewright-v1 A2 step E): `ReservedName` and `ScanSawNothing`, appended last.
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): `Component`, appended last: a printed component the Svelte reader cannot read (`split_markup`, `read_component`), or a component corpus file that is missing or misnamed.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1, the security landing, on the owner's ruling "One reductive landing first"): `RawHazard`, appended last: a printed script's text holding a raw script-data hazard or line separator (`check_raw_text`).
//! - 2026-12-03T23:20:37Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Report the affected decoder and field.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  /// Markup the generator ACCEPTED as a trusted HTML constant holds a script element in foreign content,
  /// which is the one thing the typed HTML sink exists to stop (plan D10). A real hole in the generator's
  /// check, never a corpus problem.
  #[error(
    "the generator accepted markup that html5ever parses with a `script` element in the {namespace} namespace, as the children of the {context} context: {markup:?}"
  )]
  HtmlSinkForeignScript {
    /// The accepted markup.
    markup: std::string::String,
    /// The namespace URL of the foreign `script` element.
    namespace: std::string::String,
    /// The parse context the script was found in (`Html`, `Svg` or `MathMl`).
    context: std::string::String,
  },
  /// A pair marked as shipped names something only a test host provides (`reserved_names`). Appended last.
  #[error(
    "the {language:?} names `{name}` at byte {offset}: that is a capability of the test host only, and a \
     program that ships must not use it"
  )]
  ReservedName {
    /// The reserved name found.
    name: std::string::String,
    /// The projection it was found in.
    language: crate::language::Language,
    /// The byte offset of the name in that text.
    offset: u32,
  },
  /// The reserved-name scan was handed a program and saw no syntax node at all, so it could not have found
  /// anything: a scan that cannot see is refused, never read as clean. Appended last.
  #[error("the reserved-name scan saw no node in the {language:?}: it checked nothing")]
  ScanSawNothing {
    /// The projection scanned.
    language: crate::language::Language,
  },
  /// A printed Svelte component the oracle's reader cannot read (an unclosed expression, a stray brace, a layout
  /// the printer never writes), or a component corpus file that is missing or misnamed. Appended last.
  #[error("Svelte component: {reason}")]
  Component {
    /// Why.
    reason: std::string::String,
  },
  /// A printed script's text holds an HTML script-data hazard (`</script`, `<!--` or `<script`, in any ASCII case) or
  /// a raw U+2028 or U+2029 (`check_raw_text`): how a value was spelled, which the erasure and digest checks cannot
  /// see, since both read cooked values. Appended last.
  #[error(
    "the {language:?} holds {hazard:?} raw at byte {offset}: the generator escapes every HTML script-data hazard \
     and line separator, so a printer let this one through"
  )]
  RawHazard {
    /// The hazard as markup spells it, in lower case, or the separator.
    hazard: &'static str,
    /// The projection it was found in.
    language: crate::language::Language,
    /// The byte offset where it starts: in the file, or, for a component, in its script element's text.
    offset: usize,
  },
  /// A decoder loses, invents or reads a different interface member.
  #[error("wire decoder disagreement in {name}: {reason}")]
  Decoder { name: String, reason: String },
}

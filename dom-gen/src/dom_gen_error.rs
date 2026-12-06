//! `DomGenError`: every way dom-gen refuses its input.
//!
//! A refusal names where it is: a vendored file by name, a TypeScript construct by its 1-based line in the file
//! being modelled, a hand marker by its source file, a naming collision by its names. A construct the model does not
//! represent is `Unrepresented`, never a skip: a model that silently dropped a declaration would let the agreement
//! check pass on less than the file.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): `Order`, appended last: the lib-name order ledger refuses a name.
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): `Areas` and `Format`, appended last: the area table refuses, and rustfmt over the generated Rust fails.
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): `Exclusions` and `Members`, appended last: the exclusion table refuses, and two generated members of one owner fold to one name.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): `Keys`, appended last: the key ledger refuses, or a key cannot be named.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A refusal from dom-gen.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomGenError {
  /// A vendored input is unreadable, or its bytes are not the pinned bytes.
  #[error("vendored file {file}: {reason}")]
  Vendored {
    /// The file's name inside the vendor directory.
    file: std::string::String,
    /// What is wrong with it.
    reason: std::string::String,
  },
  /// oxc reported a syntax error, so there is no tree to model.
  #[error("the TypeScript does not parse:\n{diagnostics}")]
  Parse {
    /// oxc's diagnostics, one per line.
    diagnostics: std::string::String,
  },
  /// A construct the model has no representation for.
  #[error("line {line}: the model does not represent {construct}")]
  Unrepresented {
    /// The construct's 1-based line.
    line: u32,
    /// What the construct is.
    construct: &'static str,
  },
  /// An interface is re-opened in a way that cannot be folded into one declaration.
  #[error("line {line}: `{name}` is re-opened with {reason}")]
  Merge {
    /// The re-opening's 1-based line.
    line: u32,
    /// The interface.
    name: std::string::String,
    /// Why the re-opening cannot be folded.
    reason: &'static str,
  },
  /// A name declared twice where the model holds one declaration per name.
  #[error("line {line}: `{name}` is declared again as {kind}")]
  Duplicate {
    /// The second declaration's 1-based line.
    line: u32,
    /// The name.
    name: std::string::String,
    /// What the second declaration is.
    kind: &'static str,
  },
  /// A hand-marker source file is unreadable, does not parse, or holds a shape the reader does not know.
  #[error("{file}: {reason}")]
  HandSource {
    /// The file, relative to the crate root.
    file: std::string::String,
    /// What is wrong with it.
    reason: std::string::String,
  },
  /// Two lib type names fold to one Rust name, so a marker of that name would name neither.
  #[error("the lib types {lib} all fold to the Rust name `{rust}`")]
  Collision {
    /// The Rust name.
    rust: std::string::String,
    /// The lib names, comma-separated.
    lib: std::string::String,
  },
  /// The deviation ledger does not parse, or an entry is malformed.
  #[error("the deviation ledger: {reason}")]
  Ledger {
    /// What is wrong with it.
    reason: std::string::String,
  },
  /// The lib-name order ledger (`dom-gen/lib-names.txt`) names something the model does not, or names it twice.
  #[error("the lib-name order: {reason}")]
  Order {
    /// What is wrong with it.
    reason: std::string::String,
  },
  /// The area table (`dom-gen/areas.toml`) does not parse, is stale, leaves a marker with no area, or makes the
  /// areas' features depend on each other in a cycle.
  #[error("the area table: {reason}")]
  Areas {
    /// What is wrong with it.
    reason: std::string::String,
  },
  /// rustfmt could not be run over the generated Rust, or refused it.
  #[error("formatting the generated Rust: {reason}")]
  Format {
    /// What went wrong.
    reason: std::string::String,
  },
  /// The exclusion table (`dom-gen/exclusions.toml`) does not parse, or an entry has no reason, is repeated, or
  /// names no declaration of its kind.
  #[error("the exclusion table: {reason}")]
  Exclusions {
    /// What is wrong with it.
    reason: std::string::String,
  },
  /// Two generated members of one owner would have one Rust name.
  #[error("the generated members: {reason}")]
  Members {
    /// Which members, and where.
    reason: std::string::String,
  },
  /// The key ledger (`dom-gen/keys.toml`) does not parse or names a key badly, misses a name the generated maps
  /// declare or keeps one they do not, a key's name is taken, or two lookups try the tag maps in different orders.
  #[error("the key names: {reason}")]
  Keys {
    /// What is wrong, and where.
    reason: std::string::String,
  },
}

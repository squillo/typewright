//! `StubModule`: the module a session's loader serves for one import specifier.
//!
//! An ES module under test may `import` a specifier; the executor serves only the specifiers the
//! vector declares here and refuses every other one (recorded as a `Refusal`, never a pass; typewright-v1
//! plan D8, W0-C). The stub's own text is a `ScriptSource`, so a hand stub is counted debt like any
//! other legacy script. A stub is loaded as an ES module, so its source's kind is
//! `ScriptKind::Module`; a vector that declares a classic stub is malformed, and the runner (W0-C)
//! says so rather than loading it.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `specifier`, `source`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): a stub's source kind is `Module` (every
//!   `ScriptSource` now carries its kind).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A module the executor serves for one specifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StubModule {
  /// The import specifier exactly as the importing script writes it.
  pub specifier: std::string::String,
  /// The module's text.
  pub source: crate::domain::vectors::script_source::ScriptSource,
}

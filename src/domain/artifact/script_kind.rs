//! Whether a script is a classic script or an ES module.
//!
//! The two parse and run differently (a module is always strict, has its own scope and may
//! `import`; a classic script shares the global scope and parses Annex B HTML-like comments), so
//! every artifact, check and executor carries the kind rather than guessing it from the text.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `Classic`, `Module`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// How a script is loaded and parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScriptKind {
  /// A classic script: an inline `<script>` or a `<script src>` without `type="module"`.
  Classic,
  /// An ES module: `<script type="module">`, a module worker, or an `import`ed file.
  Module,
}

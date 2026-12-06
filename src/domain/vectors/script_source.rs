//! `ScriptSource`: where a script in a session came from, generated or counted legacy debt.
//!
//! A session's preludes, its stub modules AND its script under test are each either a generated
//! artifact or LEGACY text: hand JavaScript that already exists in the tree (a test stub, a prelude,
//! the browser extension's tsc-compiled glue, a HEAD seam's hand script) passed through unchanged
//! until its owning section replaces it. `Legacy` is counted debt (typewright-v1 plan W0-A; the language
//! census counts it), never a place to put new hand script: a new script is a generated artifact or
//! it does not exist (the language law, the design book ch15 §526). It is also the ONLY door for
//! script the generator did not print: `ScriptArtifact` has no public constructor, so hand text
//! can never pass as `Generated`.
//!
//! Every source carries its `ScriptKind`, because the slot a script sits in does not decide it
//! alone (the extension's glue is a module for a module worker and a classic script otherwise), and
//! an executor never guesses a kind from the text. A prelude is classic and a stub module is a
//! module; a vector that declares otherwise is malformed, and the runner (W0-C) says so rather than
//! loading it.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `Generated`, `Legacy`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `Legacy` carries its kind (`{ kind, js }`,
//!   was `Legacy(String)`), because the script under test may now be legacy too
//!   (`ScriptSession::artifact` is a `ScriptSource`) and a legacy subject is classic or module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One script a session loads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptSource {
  /// A script the generator printed.
  Generated(crate::domain::artifact::script_artifact::ScriptArtifact),
  /// Existing hand script carried unchanged: counted debt, retired by its owning section.
  Legacy {
    /// Classic script or ES module.
    kind: crate::domain::artifact::script_kind::ScriptKind,
    /// The script text, exactly as it exists in the tree.
    js: std::string::String,
  },
}

impl ScriptSource {
  /// How the script is loaded and parsed, whichever its origin.
  pub fn kind(&self) -> crate::domain::artifact::script_kind::ScriptKind {
    match self {
      ScriptSource::Generated(artifact) => artifact.kind(),
      ScriptSource::Legacy { kind, .. } => *kind,
    }
  }

  /// The JavaScript an executor runs, whichever its origin.
  pub fn js(&self) -> &str {
    match self {
      ScriptSource::Generated(artifact) => artifact.js(),
      ScriptSource::Legacy { js, .. } => js.as_str(),
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn both_origins_answer_their_kind_and_text() {
    // Test: a generated source answers from its artifact, a legacy source from its own fields.
    // Justification: an executor loads every source through these two reads, never by origin.
    let generated = super::ScriptSource::Generated(
      crate::domain::artifact::script_artifact::ScriptArtifact::new(
        crate::domain::artifact::script_kind::ScriptKind::Module,
        std::string::String::from("typescript projection bytes"),
        std::string::String::from("javascript projection bytes"),
      ),
    );
    std::assert_eq!(
      generated.kind(),
      crate::domain::artifact::script_kind::ScriptKind::Module
    );
    std::assert_eq!(generated.js(), "javascript projection bytes");
    let legacy = super::ScriptSource::Legacy {
      kind: crate::domain::artifact::script_kind::ScriptKind::Classic,
      js: std::string::String::from("legacy script bytes"),
    };
    std::assert_eq!(
      legacy.kind(),
      crate::domain::artifact::script_kind::ScriptKind::Classic
    );
    std::assert_eq!(legacy.js(), "legacy script bytes");
  }
}

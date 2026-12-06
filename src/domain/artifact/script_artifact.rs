//! `ScriptArtifact`: one generated script, three projections, and no digest.
//!
//! `ts` is the TypeScript projection (for review and for the type verdict in QA); `js` is the
//! JavaScript projection a page or a worker runs, the type-erased projection of the same program
//! (typewright-v1 plan D4; the owner's R-Q). There is deliberately no digest field: realizer/1's integrity
//! port computes and verifies `body_sha256` (plan D7), and a second digest home would be a second
//! authority.
//!
//! ONLY THE GENERATOR BUILDS ONE. The constructor is crate-private and `compile_native` (M1B) is
//! its one caller, so a value of this type is proof that the one printer produced the text: that is
//! what lets `ScriptSource::Generated` and realizer/1's `ScriptArtifact → EmitTimeBytes` conversion
//! (plan D7) tell a generated script from hand script, as the design book ch15 §527 requires ("there is
//! no node that prints caller text verbatim"). Script that is not generated (the browser
//! extension's tsc-compiled glue, a hand stub, a HEAD seam's hand JavaScript) never becomes an
//! artifact: it reaches an executor only as counted `ScriptSource::Legacy`, which the language
//! census counts until its owning section generates it.
//!
//! The fields are private and there are no setters: an artifact is a printed value, and editing its
//! text after printing would be formatting script text outside the generator.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `new`, `kind`, `ts`, `js`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `new` is `pub(crate)` (it was public "so the
//!   harness can wrap another generator's projection pair", a door for hand script to pass as
//!   generated); non-generated script is `ScriptSource::Legacy`. Until M1B's `compile_native` calls
//!   it, a non-test build allows `dead_code` on it (the house form,
//!   `a consumer's host registration:707`); M1B deletes that attribute
//!   in the change that adds the call.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   the `allow(dead_code)` attribute on `new` is deleted: `domain::compile_native::compile_native`
//!   now calls it, as the one builder. Nothing else changes.
//! - 2026-11-29T19:24:24Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): expose the audit projection and share identical TS bytes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One generated script with its kind, shipped projections and audit TypeScript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptArtifact {
  /// Classic script or ES module.
  kind: crate::domain::artifact::script_kind::ScriptKind,
  /// The TypeScript projection.
  ts: std::string::String,
  /// The JavaScript projection.
  js: std::string::String,
  /// Stored only when the audit projection adds annotations.
  audit_ts: std::option::Option<std::string::String>,
}

impl ScriptArtifact {
  /// Builds an artifact from a kind and its two projections; the generator's builder only
  /// (`domain::compile_native::compile_native` is its one caller).
  pub(crate) fn new(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    ts: std::string::String,
    js: std::string::String,
  ) -> ScriptArtifact {
    ScriptArtifact {
      kind,
      ts,
      js,
      audit_ts: None,
    }
  }

  /// Classic script or ES module.
  pub fn kind(&self) -> crate::domain::artifact::script_kind::ScriptKind {
    self.kind
  }

  /// The TypeScript projection.
  pub fn ts(&self) -> &str {
    &self.ts
  }

  /// The JavaScript projection.
  pub fn js(&self) -> &str {
    &self.js
  }

  /// Keeps distinct audit bytes from the same printer.
  pub(crate) fn with_audit_ts(mut self, audit: std::string::String) -> Self {
    self.audit_ts = (audit != self.ts).then_some(audit);
    self
  }

  /// TypeScript with all spellable derived annotations.
  pub fn audit_ts(&self) -> &str {
    self.audit_ts.as_deref().unwrap_or(&self.ts)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_accessors_return_what_was_built() {
    // Test: kind and both projections read back unchanged.
    // Justification: an artifact is a value; reading it must never reformat it.
    let artifact = super::ScriptArtifact::new(
      crate::domain::artifact::script_kind::ScriptKind::Module,
      std::string::String::from("typescript projection bytes"),
      std::string::String::from("javascript projection bytes"),
    );
    std::assert_eq!(
      artifact.kind(),
      crate::domain::artifact::script_kind::ScriptKind::Module
    );
    std::assert_eq!(artifact.ts(), "typescript projection bytes");
    std::assert_eq!(artifact.js(), "javascript projection bytes");
  }
}

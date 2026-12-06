//! `SourceKind`: whether a generated script runs as a classic script or as an ES module.
//!
//! The corpus file name carries it (`<name>.classic.ts`), so the oracle parses each file with the
//! grammar the generator meant: a classic script and a module differ in strictness and in what is a
//! reserved word, and an oracle that parsed everything as one would pass or refuse the wrong programs.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether a script runs as a classic script or as an ES module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
  /// A classic script (the generator's `ScriptKind::Classic`).
  Classic,
  /// An ES module (the generator's `ScriptKind::Module`).
  Module,
}

impl SourceKind {
  /// The kind a corpus file name's label names, or `None` for any other label.
  pub fn from_label(label: &str) -> std::option::Option<Self> {
    match label {
      "classic" => std::option::Option::Some(Self::Classic),
      "module" => std::option::Option::Some(Self::Module),
      _ => std::option::Option::None,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_known_label_names_its_kind_and_no_other_label_does() {
    // Test: the two labels the generator writes map to the two kinds, anything else to none.
    // Justification: an unknown label must be a refusal, never a silent default kind.
    std::assert_eq!(
      super::SourceKind::from_label("classic"),
      std::option::Option::Some(super::SourceKind::Classic)
    );
    std::assert_eq!(
      super::SourceKind::from_label("module"),
      std::option::Option::Some(super::SourceKind::Module)
    );
    std::assert_eq!(
      super::SourceKind::from_label("Classic"),
      std::option::Option::None
    );
    std::assert_eq!(super::SourceKind::from_label(""), std::option::Option::None);
  }
}

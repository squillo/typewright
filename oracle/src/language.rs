//! `Language`: which of the pair's two files is being parsed, and the oxc grammar for it.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(PRD-875-EXT TW-5): NEW.

/// Which language a source text is meant to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
  /// The generator's TypeScript projection.
  TypeScript,
  /// The generator's JavaScript projection.
  JavaScript,
}

impl Language {
  /// The oxc grammar for this language and kind. The module kind is always stated, never left to
  /// oxc's detection: an oracle that guessed would accept a program under a grammar the generator
  /// never chose.
  pub fn source_type(self, kind: crate::source_kind::SourceKind) -> oxc::span::SourceType {
    match (self, kind) {
      (Self::TypeScript, crate::source_kind::SourceKind::Classic) => {
        oxc::span::SourceType::ts().with_script(true)
      }
      (Self::TypeScript, crate::source_kind::SourceKind::Module) => {
        oxc::span::SourceType::ts().with_module(true)
      }
      (Self::JavaScript, crate::source_kind::SourceKind::Classic) => {
        oxc::span::SourceType::script()
      }
      (Self::JavaScript, crate::source_kind::SourceKind::Module) => oxc::span::SourceType::mjs(),
    }
  }
}

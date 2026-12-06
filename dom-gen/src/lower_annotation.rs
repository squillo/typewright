//! `lower_annotation`: a type annotation that the construct must have.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The annotation's type, or `Unrepresented` naming `construct` when it is missing.
pub fn lower_annotation(
  annotation: std::option::Option<&oxc::ast::ast::TSTypeAnnotation<'_>>,
  line: u32,
  construct: &'static str,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::lib_type::LibType, crate::dom_gen_error::DomGenError> {
  match annotation {
    std::option::Option::Some(annotation) => {
      crate::lower_type::lower_type(&annotation.type_annotation, source)
    }
    std::option::Option::None => {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented { line, construct })
    }
  }
}

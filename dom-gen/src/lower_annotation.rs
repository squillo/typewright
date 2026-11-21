//! `lower_annotation`: a type annotation that the construct must have.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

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

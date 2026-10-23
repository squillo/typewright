//! `parse_clean`: does a source text parse, and pass oxc's early-error checks, with no error?
//!
//! The parse-back half of the ladder's R3 (PRD-875-EXT §4): it proves the printed text is a program
//! the language accepts. It does NOT yet lower the parse back to the generator's model and compare
//! (that equality is still owed), so a program that parses but means something else passes here.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(PRD-875-EXT TW-5): NEW.

/// `Ok` when `source` parses under `language` and `kind` and oxc's semantic pass (with its syntax-error
/// checks on: redeclarations, duplicate labels, and the other early errors) reports no error.
pub fn parse_clean(
  source: &str,
  language: crate::language::Language,
  kind: crate::source_kind::SourceKind,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let allocator = oxc::allocator::Allocator::default();
  let parsed = oxc::parser::Parser::new(&allocator, source, language.source_type(kind)).parse();
  if parsed.fatal_error || parsed.diagnostics.has_errors() {
    return std::result::Result::Err(crate::oracle_error::OracleError::Parse {
      language,
      diagnostics: crate::describe::describe(&parsed.diagnostics),
    });
  }
  let semantic = oxc::semantic::SemanticBuilder::new()
    .with_check_syntax_error(true)
    .build(&parsed.program);
  if semantic.diagnostics.has_errors() {
    return std::result::Result::Err(crate::oracle_error::OracleError::Parse {
      language,
      diagnostics: crate::describe::describe(&semantic.diagnostics),
    });
  }
  std::result::Result::Ok(())
}

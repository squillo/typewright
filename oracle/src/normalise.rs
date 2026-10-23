//! `normalise_js`: a JavaScript text parsed and printed by oxc, so it can be compared with `erase`.
//!
//! Both sides of the erasure comparison go through the same parser and the same printer, so what is
//! compared is the program, not its whitespace or quoting.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(PRD-875-EXT TW-5): NEW.

/// The JavaScript as oxc prints it after parsing it. The text must parse; this returns the parse
/// errors if it does not.
pub fn normalise_js(
  javascript: &str,
  kind: crate::source_kind::SourceKind,
) -> std::result::Result<std::string::String, crate::oracle_error::OracleError> {
  let allocator = oxc::allocator::Allocator::default();
  let parsed = oxc::parser::Parser::new(
    &allocator,
    javascript,
    crate::language::Language::JavaScript.source_type(kind),
  )
  .parse();
  if parsed.fatal_error || parsed.diagnostics.has_errors() {
    return std::result::Result::Err(crate::oracle_error::OracleError::Parse {
      language: crate::language::Language::JavaScript,
      diagnostics: crate::describe::describe(&parsed.diagnostics),
    });
  }
  std::result::Result::Ok(oxc::codegen::Codegen::new().build(&parsed.program).code)
}

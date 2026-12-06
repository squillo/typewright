//! `parse_clean`: does a source text parse, and pass oxc's early-error checks, with no error?
//!
//! The parse-back half of the ladder's R3 (typewright-v1 §4): it proves the printed text is a program
//! the language accepts. It does NOT yet lower the parse back to the generator's model and compare
//! (that equality is still owed), so a program that parses but means something else passes here.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-12-03T23:20:37Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Check decoder agreement on parsed TypeScript.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Ok` when `source` parses under `language` and `kind` and oxc's semantic pass (with its syntax-error
/// checks on: redeclarations, duplicate labels, and the other early errors) reports no error.
pub fn parse_clean(
  source: &str,
  language: crate::language::Language,
  kind: crate::source_kind::SourceKind,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let allocator = oxc::allocator::Allocator::default();
  let parsed = oxc::parser::Parser::new(&allocator, source, language.source_type(kind))
    .with_options(oxc::parser::ParseOptions {
      preserve_parens: false,
      ..Default::default()
    })
    .parse();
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
  if language == crate::language::Language::TypeScript {
    for name in semantic
      .semantic
      .scoping()
      .root_unresolved_references()
      .keys()
    {
      if name.starts_with("typewright$decode$") {
        return Err(crate::oracle_error::OracleError::Decoder {
          name: name.to_string(),
          reason: "missing decoder binding".into(),
        });
      }
    }
    crate::decoder_agreement::check(&parsed.program.body)?;
    for statement in &parsed.program.body {
      if let oxc::ast::ast::Statement::ExpressionStatement(statement) = statement
        && let Some(body) = crate::digest::house_iife(&statement.expression)
      {
        crate::decoder_agreement::check(&body.statements)?;
      }
    }
  }
  std::result::Result::Ok(())
}

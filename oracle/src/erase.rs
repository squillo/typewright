//! `erase`: oxc's own TypeScript strip of a TypeScript text, printed by oxc.
//!
//! This is the independent half of the erasure invariant (R4, typewright-v1 §4). The generator claims its
//! JavaScript is its TypeScript with the type annotations removed; its own tests check that claim by
//! string replacement, which is the generator vouching for itself. Here a separate implementation of
//! "remove the types" does the removal, so the claim is checked by something that did not write it.
//!
//! The options are oxc's defaults EXCEPT ONE: `only_remove_type_imports` is on. `TransformOptions` and
//! `EnvOptions` derive `Default` and are not documented to lower syntax by default; the oracle's own test
//! strips a program full of modern syntax and requires every construct to survive, so a default that
//! lowered anything reads RED there, not as a silent mismatch here. The one change is the generator's
//! contract: its JavaScript is its TypeScript with the TYPES removed. By default oxc also elides an import
//! that is never used as a value (TypeScript's import elision), which would read a correct pair that keeps
//! `import { c } from 'a'` as a mismatch; with the option on, only a type-only import is removed.
//!
//! Revision History
//! - 2026-10-23T08:30:00Z @AI(typewright-v1 TW-5): NEW.
//! - 2026-10-24T01:05:00Z @AI(typewright-v1 P2): `only_remove_type_imports` on. Found by the generated-program
//!   corpus: the strip dropped unused value imports the printer correctly kept. An empty named import is
//!   folded to a side-effect import (`fold_empty_imports`), as `normalise_js` does for the JavaScript.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The TypeScript with its types stripped by oxc, printed by oxc. The text must already parse; this
/// returns the strip's own errors if it does not.
pub fn erase(
  typescript: &str,
  kind: crate::source_kind::SourceKind,
) -> std::result::Result<std::string::String, crate::oracle_error::OracleError> {
  let allocator = oxc::allocator::Allocator::default();
  let parsed = oxc::parser::Parser::new(
    &allocator,
    typescript,
    crate::language::Language::TypeScript.source_type(kind),
  )
  .parse();
  if parsed.fatal_error || parsed.diagnostics.has_errors() {
    return std::result::Result::Err(crate::oracle_error::OracleError::Parse {
      language: crate::language::Language::TypeScript,
      diagnostics: crate::describe::describe(&parsed.diagnostics),
    });
  }
  let mut program = parsed.program;
  let scoping = oxc::semantic::SemanticBuilder::new()
    .build(&program)
    .semantic
    .into_scoping();
  let options = oxc::transformer::TransformOptions {
    typescript: oxc::transformer::TypeScriptOptions {
      only_remove_type_imports: true,
      ..oxc::transformer::TypeScriptOptions::default()
    },
    ..oxc::transformer::TransformOptions::default()
  };
  let transformed =
    oxc::transformer::Transformer::new(&allocator, std::path::Path::new("oracle.ts"), &options)
      .build_with_scoping(scoping, &mut program);
  if transformed.diagnostics.has_errors() {
    return std::result::Result::Err(crate::oracle_error::OracleError::Transform {
      diagnostics: crate::describe::describe(&transformed.diagnostics),
    });
  }
  crate::fold_empty_imports::fold_empty_imports(&mut program);
  std::result::Result::Ok(oxc::codegen::Codegen::new().build(&program).code)
}

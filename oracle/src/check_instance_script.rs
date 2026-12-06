//! `check_instance_script`: the oracle's verdict on a component's two instance scripts.
//!
//! The same three checks as `check_pair` (each script parses clean as a module, and oxc's strip of the TypeScript
//! prints what oxc prints for the JavaScript) with ONE difference. When oxc's strip removes every import and export
//! of a file, it adds `export {};` so the file stays a module, as TypeScript does. A Svelte instance script is not a
//! file of its own: Svelte compiles it into the component's module, and its own type strip removes an `import type`
//! and adds nothing. So when the TypeScript script writes no export of its own, a trailing `export {};` in the strip
//! is that marker and is not part of the program compared. A JavaScript that printed `export {};` there is still a
//! mismatch, and a TypeScript script that writes an export keeps the strip as it is.
//!
//! Found on 2026-11-19 by the first component whose only import was a type import (`svelte_type_import`).
//!
//! Revision History
//! - 2026-11-19T23:35:00Z @AI(typewright-v1, Svelte imports, on the owner's ruling "Typed imports field"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The marker oxc's strip ends a module with when it removed every import and export.
const MODULE_MARKER: &str = "export {};\n";

/// `Ok` when the JavaScript instance script is the TypeScript one with its types removed, read as Svelte reads it.
pub fn check_instance_script(
  typescript: &str,
  javascript: &str,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  let kind = crate::source_kind::SourceKind::Module;
  crate::parse_clean::parse_clean(typescript, crate::language::Language::TypeScript, kind)?;
  crate::parse_clean::parse_clean(javascript, crate::language::Language::JavaScript, kind)?;
  let stripped = crate::erase::erase(typescript, kind)?;
  let erased = match (
    writes_export(typescript),
    stripped.strip_suffix(MODULE_MARKER),
  ) {
    (false, std::option::Option::Some(program)) => std::string::String::from(program),
    _ => stripped,
  };
  let normalised = crate::normalise::normalise_js(javascript, kind)?;
  if erased == normalised {
    std::result::Result::Ok(())
  } else {
    std::result::Result::Err(crate::oracle_error::OracleError::Mismatch {
      erased,
      javascript: normalised,
    })
  }
}

/// Whether `typescript`, read as a module, has an export statement at its top level. It has already parsed clean.
fn writes_export(typescript: &str) -> bool {
  let allocator = oxc::allocator::Allocator::default();
  let parsed = oxc::parser::Parser::new(
    &allocator,
    typescript,
    crate::language::Language::TypeScript.source_type(crate::source_kind::SourceKind::Module),
  )
  .parse();
  parsed.program.body.iter().any(|statement| {
    std::matches!(
      statement,
      oxc::ast::ast::Statement::ExportAllDeclaration(_)
        | oxc::ast::ast::Statement::ExportDefaultDeclaration(_)
        | oxc::ast::ast::Statement::ExportNamedDeclaration(_)
        | oxc::ast::ast::Statement::TSExportAssignment(_)
        | oxc::ast::ast::Statement::TSNamespaceExportDeclaration(_)
    )
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_script_whose_types_alone_made_it_a_module_strips_to_its_statements() {
    // Test: `import type` alone strips to an empty script, and with a statement to that statement, each against
    // the JavaScript Svelte's strip gives.
    // Justification: the marker keeps a FILE a module; an instance script is compiled into the component's module,
    // so the printer's JavaScript has no marker, and that is correct.
    std::assert!(super::check_instance_script("import type { S } from 's';\n", "").is_ok());
    std::assert!(
      super::check_instance_script(
        "import type { S } from 's';\nconst v: S | null = null;\n",
        "const v = null;\n"
      )
      .is_ok()
    );
  }

  #[test]
  fn the_marker_is_still_a_mismatch_where_svelte_would_not_have_it() {
    // Test: a JavaScript that printed `export {};` for a type-only TypeScript script is a mismatch, and a TypeScript
    // script that writes `export {}` itself keeps it, so an empty JavaScript is a mismatch.
    // Justification: the rule folds only the strip's own marker; it must not excuse a printer that wrote one, nor
    // drop an export the TypeScript wrote.
    std::assert!(std::matches!(
      super::check_instance_script("import type { S } from 's';\n", "export {};\n"),
      std::result::Result::Err(crate::oracle_error::OracleError::Mismatch { .. })
    ));
    std::assert!(std::matches!(
      super::check_instance_script("import type { S } from 's';\nexport {};\n", ""),
      std::result::Result::Err(crate::oracle_error::OracleError::Mismatch { .. })
    ));
  }

  #[test]
  fn a_value_import_is_compared_as_check_pair_compares_it() {
    // Test: a script with a value import and a type import matches the JavaScript that keeps the value import, and
    // not one that dropped it.
    // Justification: only the marker is folded; every other line of the strip is compared as before.
    let typescript = "import { page } from '$app/state';\nimport type { S } from 's';\nconst v: S | null = null;\n";
    std::assert!(
      super::check_instance_script(
        typescript,
        "import { page } from '$app/state';\nconst v = null;\n"
      )
      .is_ok()
    );
    std::assert!(std::matches!(
      super::check_instance_script(typescript, "const v = null;\n"),
      std::result::Result::Err(crate::oracle_error::OracleError::Mismatch { .. })
    ));
  }
}

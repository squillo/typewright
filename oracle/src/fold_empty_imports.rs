//! `fold_empty_imports`: spell `import {} from 'x'` as `import 'x'`, in a parsed program.
//!
//! The two are the same program: both load the module and bind nothing. oxc's TypeScript strip rewrites
//! the first to the second, and its parser keeps them apart, so a pair that is correct would read as an
//! erasure mismatch only because of that spelling. Both sides of the erasure comparison are folded the
//! same way (`erase` and `normalise_js`), so what is compared is the program.
//!
//! This is ONLY for the erasure comparison. The digest check (`check_digest`) still tells the two forms
//! apart against the generator's model, so a printer that wrote the wrong one is caught there.
//!
//! Revision History
//! - 2026-10-24T01:15:00Z @AI(typewright-v1 P2): NEW. Found by the generated-program corpus: `import {} from
//!   "x"` was erased to `import "x"` by oxc and compared against the printer's correct `import {} from "x"`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Folds every empty named import in `program`'s top level to a side-effect import.
pub fn fold_empty_imports(program: &mut oxc::ast::ast::Program<'_>) {
  for statement in program.body.iter_mut() {
    if let oxc::ast::ast::Statement::ImportDeclaration(import) = statement
      && import
        .specifiers
        .as_ref()
        .is_some_and(|specifiers| specifiers.is_empty())
    {
      import.specifiers = std::option::Option::None;
    }
  }
}

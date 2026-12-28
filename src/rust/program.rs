//! `Program`: what a typed script builds, printed.
//!
//! Every `Script` constructor returns one. It holds the script's two projections, the TypeScript (`ts`) and the
//! JavaScript (`js`), printed once when the script is built, and the kind of script they are (`kind`). It has no
//! public constructor, so the typed layer is the only way to write the TypeScript a `Program` holds (0.2.0 Phase D,
//! the door, on the owner's ruling "Opaque output").
//!
//! Until the crate's own tests that read the body model move into the crate, `module` (hidden from the
//! documentation) gives it back to them. It adds no door while `domain` is public, and it is removed when `domain`
//! becomes crate-private.
//!
//! Revision History
//! - 2026-12-24T17:45:45Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): NEW.

/// A built typed script: its TypeScript and JavaScript projections and its kind.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
  /// The body model the script built.
  module: crate::domain::ts_module::module::TsModule,
  /// Both projections, printed when the script was built.
  artifact: crate::domain::artifact::script_artifact::ScriptArtifact,
}

impl Program {
  /// Prints `module`, which a `Script` constructor built, in both projections.
  pub(crate) fn of(module: crate::domain::ts_module::module::TsModule) -> Self {
    let artifact = crate::domain::compile_native::compile_native(&module);
    Self { module, artifact }
  }

  /// Classic script or ES module.
  pub fn kind(&self) -> crate::rust::script_kind::ScriptKind {
    self.artifact.kind()
  }

  /// The TypeScript projection.
  pub fn ts(&self) -> &str {
    self.artifact.ts()
  }

  /// The JavaScript projection.
  pub fn js(&self) -> &str {
    self.artifact.js()
  }

  /// The body model the script built, for the crate's own tests until they move into the crate. Transitional:
  /// removed when `domain` becomes crate-private (0.2.0 Phase D).
  #[doc(hidden)]
  pub fn module(&self) -> &crate::domain::ts_module::module::TsModule {
    &self.module
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_program_reads_back_what_its_module_prints()
  -> std::result::Result<(), crate::error::ident_error::IdentError> {
    // Test: a module of one `const`, as a classic script and as an ES module, printed through `Program::of` reads
    // back the same kind, TypeScript and JavaScript as `compile_native` of the same module, the two projections
    // differ by the annotation, and `module` gives back the module it was printed from.
    // Justification: `Program` is the only door to a built script's text, so it must give exactly what the printer
    // gives, neither projection swapped nor the kind lost (a kind fixed to either one fails the other); and the
    // crate's tests that read the model rely on `module` until they move into the crate.
    for kind in [
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::artifact::script_kind::ScriptKind::Module,
    ] {
      let module = crate::domain::ts_module::module::TsModule::iife(
        kind,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        std::vec![crate::domain::ts_module::stmt::Stmt::Const {
          binding: crate::domain::ts_module::binding::Binding::typed(
            crate::domain::js_literal::js_ident::JsIdent::new("label")?,
            crate::domain::ts_module::types::TsType::String,
          ),
          init: crate::domain::ts_module::expr::Expr::string("go"),
        }],
      );
      let printed = crate::domain::compile_native::compile_native(&module);
      let program = super::Program::of(module.clone());
      std::assert_eq!(
        (program.kind(), program.ts(), program.js()),
        (printed.kind(), printed.ts(), printed.js())
      );
      std::assert_eq!(program.kind(), kind);
      std::assert_ne!(program.ts(), program.js());
      std::assert_eq!(program.module(), &module);
    }
    std::result::Result::Ok(())
  }
}

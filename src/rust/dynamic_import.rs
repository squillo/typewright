//! `import(specifier)` in the typed layer: a promise of `unknown`, so the namespace is used only after a decoder or a
//! guard narrows it (`Ex::then_decode`).
//!
//! Revision History
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `import(specifier)`, typed `Promise<unknown>` (`Expr::DynamicImport`). The specifier is sealed: a compile-time
  /// constant or an `ExtensionUrl`. An extension URL reads the global `chrome`, so the name is held as `Date.now()`
  /// holds `Date`, and the script can never declare it.
  ///
  /// # Errors
  ///
  /// `Redeclared` for an extension URL while one of the script's own declarations holds the name `chrome`, since the
  /// call would then read that declaration.
  pub fn dynamic_import(
    &mut self,
    specifier: crate::domain::ts_module::import_specifier::ImportSpecifier,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::unknown::Unknown>>,
    crate::error::build_error::BuildError,
  > {
    if specifier.module_path().is_none() {
      self
        .scope
        .ambient(crate::domain::ts_module::host_member::CHROME)?;
    }
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::dynamic_import(specifier),
      std::vec::Vec::new(),
    ))
  }
}

#[cfg(test)]
mod tests {
  struct Shim;

  impl crate::domain::ts_module::static_path::StaticPath for Shim {
    const PATH: &'static str = "wasm/shim.js";
  }

  /// The extension URL of `Shim` as a specifier.
  fn url() -> crate::domain::ts_module::import_specifier::ImportSpecifier {
    crate::domain::ts_module::import_specifier::ImportSpecifier::extension_url(
      crate::domain::ts_module::extension_url::ExtensionUrl::get_url::<Shim>(),
    )
  }

  #[test]
  fn an_import_prints_as_a_promise_of_unknown_and_holds_chrome_for_an_extension_url()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a script that runs the import of a constant and of an extension URL prints both, each asserted
    // `Promise<unknown>` in TypeScript; after the extension URL, a declaration of `chrome` is `Redeclared`, and an
    // extension URL after a declaration of `chrome` is `Redeclared` too, while a constant after it is not.
    // Justification: the import's value is `unknown` until narrowed, and the printed `chrome.runtime.getURL` must
    // read the extension API, never a binding of the script's own.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let local = b.dynamic_import(
          crate::domain::ts_module::import_specifier::ImportSpecifier::literal::<Shim>(),
        )?;
        b.run(&local)?;
        let packaged = b.dynamic_import(url())?;
        b.run(&packaged)?;
        let number = b.number(1.0);
        std::assert!(std::matches!(
          b.constant("chrome", &number),
          std::result::Result::Err(crate::error::build_error::BuildError::Redeclared { .. })
        ));
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  (import('wasm/shim.js') as Promise< unknown>);\n  (import(chrome.runtime.getURL('wasm/shim.js')) as Promise< unknown>);\n})();\n"
    );
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let number = b.number(1.0);
        b.constant("chrome", &number)?;
        std::assert!(
          b.dynamic_import(
            crate::domain::ts_module::import_specifier::ImportSpecifier::literal::<Shim>()
          )
          .is_ok()
        );
        std::assert_eq!(
          b.dynamic_import(url()).map(|_| ()),
          std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
            ident: std::string::String::from("chrome"),
          })
        );
        std::result::Result::Ok(())
      },
    )?;
    std::result::Result::Ok(())
  }
}

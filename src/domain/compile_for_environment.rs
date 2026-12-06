//! `compile_for_environment`: the audited door to an artifact (TW-10 E2).
//!
//! It runs the capability audit (`environment::audit`) over the finished module for the environment its consumer
//! names, and only on a pass compiles it through `compile_native`, the one builder of `ScriptArtifact`s. A refusal
//! is the audit's own, typed (`EnvironmentRefusal`), and is answered before any text is printed. The crossing port
//! is the consumer's choice, as the environment is (the design book ch15 §427): neither has a default here.
//!
//! `compile_native` stays the door for a module that names no environment, so nothing that compiles today changes.
//!
//! Revision History
//! - 2026-11-20T05:11:40Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): NEW, with its tests.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `compile_for_environment` takes a module in any vocabulary, `V` inferred from the module; no answer changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Compiles `module` for `environment`: the audit first, then the artifact `compile_native` builds. `port`
/// answers which host call hands code between environments.
///
/// ```
/// let module = typewright::domain::ts_module::module::TsModule::iife(
///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
///   std::vec![typewright::domain::ts_module::stmt::Stmt::Expression(
///     typewright::domain::ts_module::expr::Expr::ident(
///       typewright::domain::js_literal::js_ident::JsIdent::new("document")?,
///     ),
///   )],
/// );
/// let port = typewright::adapters::web_extension_scripting::WebExtensionScripting;
/// let page = typewright::domain::compile_for_environment::compile_for_environment(
///   &module,
///   typewright::domain::environment::target_environment::Environment::Page,
///   &port,
/// )?;
/// std::assert_eq!(page, typewright::domain::compile_native::compile_native(&module));
/// let worker = typewright::domain::compile_for_environment::compile_for_environment(
///   &module,
///   typewright::domain::environment::target_environment::Environment::Worker,
///   &port,
/// );
/// std::assert_eq!(
///   worker.map_err(|refusal| refusal.to_string()),
///   std::result::Result::Err(
///     typewright::domain::environment::environment_refusal::EnvironmentRefusal::Global {
///       environment: typewright::domain::environment::target_environment::Environment::Worker,
///       capability: typewright::domain::environment::capability::Capability::Dom,
///       name: std::string::String::from("document"),
///     }
///     .to_string()
///   )
/// );
/// # std::result::Result::<(), std::boxed::Box<dyn std::error::Error>>::Ok(())
/// ```
pub fn compile_for_environment<
  V: crate::domain::ts_module::vocabulary::Vocabulary,
  P: crate::ports::crossing_port::CrossingPort + ?Sized,
>(
  module: &crate::domain::ts_module::module::TsModule<V>,
  environment: crate::domain::environment::target_environment::Environment,
  port: &P,
) -> std::result::Result<
  crate::domain::artifact::script_artifact::ScriptArtifact,
  crate::domain::environment::environment_refusal::EnvironmentRefusal,
> {
  crate::domain::environment::audit::audit(module, environment, port)?;
  std::result::Result::Ok(crate::domain::compile_native::compile_native(module))
}

#[cfg(test)]
mod tests {
  /// A one-statement classic module.
  fn module(
    statement: crate::domain::ts_module::stmt::Stmt,
  ) -> crate::domain::ts_module::module::TsModule {
    crate::domain::ts_module::module::TsModule::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![statement],
    )
  }

  /// `name` as a free reference.
  fn free(name: &str) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::ident(
      crate::domain::js_literal::js_ident::JsIdent::new(name)
        .expect("a test name is an identifier"),
    )
  }

  #[test]
  fn a_module_that_passes_the_audit_compiles_to_the_native_artifact_and_one_that_fails_prints_nothing()
   {
    // Test: `setTimeout(...)` passes in a worker and compiles to `compile_native`'s artifact, byte for byte;
    // `document` in the same worker is the audit's own refusal.
    // Justification: the door adds the audit and nothing else, so a passing module's text never differs from
    // the unaudited door's, and a failing one never reaches the printer.
    let port = crate::adapters::chromium_scripting::ChromiumScripting;
    let worker = crate::domain::environment::target_environment::Environment::Worker;
    let timer = module(crate::domain::ts_module::stmt::Stmt::Expression(
      crate::domain::ts_module::expr::Expr::call(free("setTimeout"), std::vec::Vec::new()),
    ));
    std::assert_eq!(
      super::compile_for_environment(&timer, worker, &port),
      std::result::Result::Ok(crate::domain::compile_native::compile_native(&timer))
    );
    let page = module(crate::domain::ts_module::stmt::Stmt::Expression(free(
      "document",
    )));
    std::assert_eq!(
      super::compile_for_environment(&page, worker, &port),
      std::result::Result::Err(
        crate::domain::environment::audit::audit(&page, worker, &port).unwrap_err()
      )
    );
  }
}

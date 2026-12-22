//! `Script`: the entry point of the typed layer, building a whole module from typed statements.
//!
//! `Script::iife` runs a build closure over the root block and returns the body-model `TsModule`,
//! which `compile_native` prints in both projections. The closure is higher-ranked over the script's
//! brand, so nothing it builds can be carried out of it or into another script: a handle from one
//! script is a compile error in another.
//!
//! Each constructor fixes where the script runs (TW-10 E3, the plan's "distinct constructors per environment"):
//! `iife` builds for a page (`InPage`), `content_script_iife` for a content script, `service_worker_iife` for an
//! extension's service worker and `worker_iife` for a plain worker. Every block of the script carries that place,
//! so a builder that needs a capability the place lacks (`Block::document` outside the DOM) does not compile.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `iife`.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): `iife` builds for `InPage` (its output unchanged); `content_script_iife`, `service_worker_iife` and `worker_iife`, each fixing its place; one private builder behind the four; tests.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-29T17:32:59Z @AI(typewright-v1 FS, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Build the policy from the finished root body’s reads.
//! - 2026-11-30T18:29:45Z @AI(typewright-v1 the typed-layer provenance flag, on the owner's ruling "Provenance flag (Recommended)"): the module it builds is marked as the typed layer's (`TsModule::from_typed_layer`); its test, appended LAST.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:30:58Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `module_iife` (behind the `ts-rs` feature) and the private `finished`, appended last: `built` hands its new scope to `finished`, which holds the body it held (no printed byte changes); with ts-rs bindings the script is an ES module of their `import type`s and the house IIFE.
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `finished` refuses a forward function declared and never defined (`BuildError::ForwardUndefined`), after the build closure and before the body is used.
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): `finished` no longer refuses a forward function declared and never defined: `Block::forward` takes its body in the same call, so one never defined does not compile; no printed byte changes.
//! - 2026-12-22T03:42:34Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `module_iife` loses its `shared` parameter (a shared decode takes its bindings at the call) and marks its scope as importing at its top level; `finished` prints the shared types as top-level `import type`s for that script, as before, and as local aliases at the top of the IIFE for every other (`type N = import('…').N;`); no existing printed byte changes.

/// Builds typed scripts.
#[derive(Debug, Clone, Copy)]
pub struct Script;

impl Script {
  /// The house IIFE around the statements `build` writes.
  ///
  /// ```
  /// let module = typewright::rust::script::Script::iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ///   |block| {
  ///     let selector = block.string("[data-role=\"media\"]");
  ///     let media = block.constant("MEDIA", &selector)?;
  ///     let document = block.document();
  ///     let found = document.query_selector(&media)?;
  ///     block.constant("found", &found)?;
  ///     std::result::Result::Ok(())
  ///   },
  /// )?;
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(
  ///   artifact.js(),
  ///   "(function () {\n  const MEDIA = '[data-role=\"media\"]';\n  const found = document.querySelector(MEDIA);\n})();\n"
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  pub fn iife<F>(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    build: F,
  ) -> std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    Script::built(
      kind,
      style,
      build,
      crate::domain::environment::target_environment::Environment::Page,
    )
  }

  /// The house IIFE around the statements `build` writes, for an extension's content script: the page's DOM, in
  /// an isolated world.
  ///
  /// ```
  /// let module = typewright::rust::script::Script::content_script_iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ///   |block| {
  ///     let document = block.document();
  ///     block.constant("root", &document)?;
  ///     std::result::Result::Ok(())
  ///   },
  /// )?;
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(artifact.js(), "(function () {\n  const root = document;\n})();\n");
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  pub fn content_script_iife<F>(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    build: F,
  ) -> std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_content_script::InContentScript,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    Script::built(
      kind,
      style,
      build,
      crate::domain::environment::target_environment::Environment::ContentScript,
    )
  }

  /// The house IIFE around the statements `build` writes, for an extension's service worker: no DOM, so its
  /// blocks have no `document` and no `instanceof` check of a DOM class.
  ///
  /// ```
  /// let module = typewright::rust::script::Script::service_worker_iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ///   |block| {
  ///     let scope = block.global_this();
  ///     block.constant("scope", &scope)?;
  ///     std::result::Result::Ok(())
  ///   },
  /// )?;
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(artifact.js(), "(function () {\n  const scope = globalThis;\n})();\n");
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  pub fn service_worker_iife<F>(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    build: F,
  ) -> std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_service_worker::InServiceWorker,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    Script::built(
      kind,
      style,
      build,
      crate::domain::environment::target_environment::Environment::ServiceWorker,
    )
  }

  /// The house IIFE around the statements `build` writes, for a plain worker: no DOM and no extension API.
  ///
  /// ```
  /// let module = typewright::rust::script::Script::worker_iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ///   |block| {
  ///     let ready = block.boolean(true);
  ///     block.constant("ready", &ready)?;
  ///     std::result::Result::Ok(())
  ///   },
  /// )?;
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(artifact.js(), "(function () {\n  const ready = true;\n})();\n");
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  pub fn worker_iife<F>(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    build: F,
  ) -> std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_worker::InWorker,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    Script::built(
      kind,
      style,
      build,
      crate::domain::environment::target_environment::Environment::Worker,
    )
  }

  /// The one builder behind the four constructors: the root block at `At`, then the house IIFE around it.
  fn built<At, F>(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    build: F,
    environment: crate::domain::environment::target_environment::Environment,
  ) -> std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >
  where
    At: crate::rust::place::Place,
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let scope = crate::rust::scope::Scope::new(environment)?;
    Script::finished(kind, style, build, scope)
  }

  /// An ES module: the `import type`s of the types its shared decodes take from ts-rs's bindings, then the house IIFE
  /// around the statements `build` writes, for a page. A `then_decode_shared::<R>(b, &shared)` in it imports `R` and
  /// every type `R` reaches at the top level (`import type { R } from './bindings/R';`) instead of declaring them,
  /// once ts-rs's declarations agree with `R`'s serde trace; every other script aliases them at the top of its IIFE
  /// instead. Everything else prints as `iife` prints it. Its kind is `Module`, and once it imports, its JavaScript
  /// ends with `export {};`, so it stays a module when the type imports are erased.
  ///
  /// ```
  /// let module = typewright::rust::script::Script::module_iife(
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ///   |block| {
  ///     block.constant("ready", &block.boolean(true))?;
  ///     std::result::Result::Ok(())
  ///   },
  /// )?;
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(artifact.ts(), "(function () {\n  const ready = true;\n})();\n");
  /// std::assert_eq!(
  ///   artifact.kind(),
  ///   typewright::domain::artifact::script_kind::ScriptKind::Module
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  #[cfg(feature = "ts-rs")]
  pub fn module_iife<F>(
    style: crate::domain::ts_module::print_style::PrintStyle,
    build: F,
  ) -> std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let mut scope = crate::rust::scope::Scope::new(
      crate::domain::environment::target_environment::Environment::Page,
    )?;
    scope.top_level_imports = true;
    Script::finished(
      crate::domain::artifact::script_kind::ScriptKind::Module,
      style,
      build,
      scope,
    )
  }

  /// The root block of `scope` at `At`, then the house IIFE around it. With `ts-rs`, the types the script's shared
  /// decodes take from ts-rs's bindings are imported at the top level of an ES module around that IIFE when the
  /// script imports there (`Script::module_iife`), and aliased at the top of the IIFE otherwise.
  fn finished<'s, At, F>(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    style: crate::domain::ts_module::print_style::PrintStyle,
    build: F,
    mut scope: crate::rust::scope::Scope<'s>,
  ) -> std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >
  where
    At: crate::rust::place::Place,
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let mut root = crate::rust::block::Block::root(&mut scope);
    build(&mut root)?;
    let mut body = root.into_stmts();
    let urls = scope.script_urls();
    #[cfg(feature = "serde-trace")]
    {
      let mut local = scope.data.statements()?;
      local.append(&mut body);
      body = local;
    }
    if !urls.is_empty() {
      let first_value = body
        .iter()
        .take_while(|stmt| {
          matches!(
            stmt,
            crate::domain::ts_module::stmt::Stmt::LocalInterface(_)
              | crate::domain::ts_module::stmt::Stmt::LocalAlias(_)
          )
        })
        .count();
      body.insert(
        first_value,
        crate::rust::script_loader::ScriptLoader::policy(&urls),
      );
    }
    #[cfg(feature = "ts-rs")]
    let mut module = match scope.top_level_imports {
      true => {
        let mut items = scope.data.imports()?;
        items.push(crate::domain::ts_module::module_item::ModuleItem::Run(body));
        crate::domain::ts_module::module::TsModule::module(style, items)
      }
      false => {
        let mut local = scope.data.aliases()?;
        local.append(&mut body);
        crate::domain::ts_module::module::TsModule::iife(kind, style, local)
      }
    };
    #[cfg(not(feature = "ts-rs"))]
    let mut module = crate::domain::ts_module::module::TsModule::iife(kind, style, body);
    module.foreign = scope.foreign;
    module.from_typed_layer = true;
    Ok(module)
  }
}

#[cfg(test)]
mod tests {
  type Environment = crate::domain::environment::target_environment::Environment;
  type Built = std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >;

  /// The audit of `module` in `environment`, through the Chromium adapter.
  fn audited(
    module: &crate::domain::ts_module::module::TsModule,
    environment: Environment,
  ) -> bool {
    crate::domain::environment::audit::audit(
      module,
      environment,
      &crate::adapters::chromium_scripting::ChromiumScripting,
    )
    .is_ok()
  }

  #[test]
  fn each_constructor_builds_a_script_the_audit_admits_where_it_runs()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a page script and a content script that read `document` pass the audit for a page and a content
    // script and fail it for a service worker and a worker; a service worker script and a worker script that
    // read `globalThis` pass it in all four.
    // Justification: the typestate (Rust says it) and the capability audit (a walk of the finished module) are
    // two guards of one rule; a constructor whose place had the DOM while its environment did not would build a
    // script the audit refuses. The DOM-free scripts compile only because their places lack `document`.
    let kind = crate::domain::artifact::script_kind::ScriptKind::Classic;
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let page: Built = super::Script::iife(kind, style, |block| {
      let document = block.document();
      block.constant("root", &document).map(|_| ())
    });
    let content: Built = super::Script::content_script_iife(kind, style, |block| {
      let document = block.document();
      block.constant("root", &document).map(|_| ())
    });
    let worker: Built = super::Script::service_worker_iife(kind, style, |block| {
      let scope = block.global_this();
      block.constant("scope", &scope).map(|_| ())
    });
    let plain: Built = super::Script::worker_iife(kind, style, |block| {
      let scope = block.global_this();
      block.constant("scope", &scope).map(|_| ())
    });
    for dom in [page?, content?] {
      std::assert!(audited(&dom, Environment::Page));
      std::assert!(audited(&dom, Environment::ContentScript));
      std::assert!(!audited(&dom, Environment::ServiceWorker));
      std::assert!(!audited(&dom, Environment::Worker));
    }
    for free in [worker?, plain?] {
      for environment in Environment::ALL {
        std::assert!(audited(&free, environment), "{environment}");
      }
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn a_script_is_the_typed_layers_and_a_model_module_is_not()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a module `Script` builds answers `from_typed_layer` with true; `TsModule::iife` of the same statements and
    // `TsModule::module` answer false.
    // Justification: the corpus writers label a program by this answer alone, so a model module that answered true
    // would be given a type verdict it was never built to pass, and a script that answered false would be written
    // with no label; copying a script's statements does not make a model module the typed layer's.
    let script = super::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.constant("count", &b.number(1.0))?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert!(script.from_typed_layer());
    let copied = crate::domain::ts_module::module::TsModule::iife(
      script.kind(),
      script.style(),
      script.body().to_vec(),
    );
    std::assert!(!copied.from_typed_layer());
    std::assert!(
      !crate::domain::ts_module::module::TsModule::module(
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        std::vec::Vec::new(),
      )
      .from_typed_layer()
    );
    std::result::Result::Ok(())
  }
}

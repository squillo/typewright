//! `then_decode_shared::<R>`: decode as `then_decode` does, and take `R`'s declarations from ts-rs's bindings.
//!
//! ts-rs owns the shared TypeScript declarations; typewright adds the run-time proof (the owner's ruling "Build
//! option A (Recommended)"). The decoder is built from `R`'s serde trace exactly as `then_decode` builds it (the
//! owner's ruling "Trace its serde impl" stands: serde's own `Deserialize` is the source of truth for the wire). What
//! changes is where the types are declared: before anything is registered, ts-rs's declaration of `R` and of every
//! type it reaches, read under the bindings given at the call, is compared with the trace (`TsRsAgreement::check`),
//! and only when they agree is each one taken from those bindings instead of declared again. A disagreement is a
//! `BuildError::TsRs`.
//!
//! A shared decode is valid in every script (the owner's ruling "Everywhere, bytes kept (Recommended)"). A script
//! `Script::module_iife` builds imports each type at its top level (`import type { Page } from './bindings/Page';`).
//! Every other script, a classic IIFE, a content script or a worker, has no top level to import at, so it aliases
//! each one at the top of its body, in the order of their names and from the same specifier
//! (`type Page = import('./bindings/Page').Page;`). Either way the JavaScript holds no import. One name taken from
//! two specifiers in one script is refused (`BuildError::Data`, "imported from both").
//!
//! Revision History
//! - 2026-12-09T03:27:05Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.
//! - 2026-12-22T03:42:34Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): the bindings are an argument, `shared`, so the decode is valid in every script and `TsRsError::NoBindings`, its refusal in a script without them, is gone; the module doc says where each script declares the types it takes, and a doctest shows a worker's aliases.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s> crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::unknown::Unknown>> {
  /// The payload decoded as `R` by the decoder of its serde trace, with `R` and every type it reaches taken from
  /// `shared`, ts-rs's bindings, once ts-rs's declarations agree with the trace: imported at the top level of a
  /// `Script::module_iife` script, and aliased at the top of the body of any other.
  ///
  /// ```
  /// let shared = typewright::rust::serde_trace::ts_rs_bindings::TsRsBindings::new(
  ///   "./bindings",
  ///   ts_rs::Config::new().with_large_int("number"),
  /// )?;
  /// let program = typewright::rust::script::Script::worker_iife(
  ///   typewright::rust::script_kind::ScriptKind::Classic,
  ///   typewright::rust::print_style::PrintStyle::SingleQuote,
  ///   |b| {
  ///     let body = b.reject::<typewright::rust::unknown::Unknown, _>(&b.string("offline"))?;
  ///     let page =
  ///       body.then_decode_shared::<typewright::examples::shared_page::SharedPage>(b, &shared)?;
  ///     b.run(&page)
  ///   },
  /// )?;
  /// std::assert!(program.ts().starts_with(
  ///   "(function () {\n  type SharedItem = import('./bindings/SharedItem').SharedItem;\n  type SharedPage = import('./bindings/SharedPage').SharedPage;\n"
  /// ));
  /// std::assert!(!program.js().contains("import"));
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  pub fn then_decode_shared<R: crate::rust::serde_trace::schema::Schema + ts_rs::TS>(
    &self,
    b: &mut crate::rust::block::Block<
      's,
      '_,
      impl crate::rust::ty::Ty,
      impl crate::rust::place::Place,
    >,
    shared: &crate::rust::serde_trace::ts_rs_bindings::TsRsBindings,
  ) -> Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::serde_trace::data::Data<R>>>,
    crate::error::build_error::BuildError,
  > {
    b.scope.check(self.refs())?;
    let decls = crate::rust::serde_trace::data::Data::<R>::declarations()?;
    let imports = shared.imports::<R>(&decls)?;
    b.scope.data.share(imports)?;
    self.then_decode::<R>(b)
  }
}

//! `then_decode_shared::<R>`: decode as `then_decode` does, and import `R`'s declarations from ts-rs's bindings.
//!
//! ts-rs owns the shared TypeScript declarations; typewright adds the run-time proof (the owner's ruling "Build
//! option A (Recommended)"). The decoder is built from `R`'s serde trace exactly as `then_decode` builds it (the
//! owner's ruling "Trace its serde impl" stands: serde's own `Deserialize` is the source of truth for the wire). What
//! changes is where the types are declared: before anything is registered, ts-rs's declaration of `R` and of every
//! type it reaches is compared with the trace (`TsRsAgreement::check`), and only when they agree is each one
//! imported from the script's bindings (`import type { Page } from './bindings/Page';`) instead of declared again.
//! A disagreement, or a script with no bindings (a classic IIFE cannot import), is a `BuildError::TsRs`.
//!
//! Revision History
//! - 2026-12-09T03:27:05Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

impl<'s> crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::unknown::Unknown>> {
  /// The payload decoded as `R` by the decoder of its serde trace, with `R` and every type it reaches imported from
  /// the script's ts-rs bindings once ts-rs's declarations agree with the trace.
  pub fn then_decode_shared<R: crate::rust::serde_trace::schema::Schema + ts_rs::TS>(
    &self,
    b: &mut crate::rust::block::Block<
      's,
      '_,
      impl crate::rust::ty::Ty,
      impl crate::rust::place::Place,
    >,
  ) -> Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::serde_trace::data::Data<R>>>,
    crate::error::build_error::BuildError,
  > {
    b.scope.check(self.refs())?;
    let decls = crate::rust::serde_trace::data::Data::<R>::declarations()?;
    let imports = b
      .scope
      .shared
      .as_ref()
      .ok_or(crate::error::ts_rs_error::TsRsError::NoBindings)?
      .imports::<R>(&decls)?;
    b.scope.data.share(imports)?;
    self.then_decode::<R>(b)
  }
}

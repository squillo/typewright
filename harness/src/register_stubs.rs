//! `register_stubs`: parse each declared stub module and hand it to the loader under its specifier.
//!
//! Every stub is parsed before the module under test runs, so a stub that does not parse fails the
//! session as THAT stub's failure (`stub <specifier>`), not as an obscure error in its importer. A stub is
//! only evaluated if something imports it; one nothing imports is parsed and never run. The caller has
//! already run `check_stubs`, so a duplicate specifier cannot reach here.
//!
//! Revision History
//! - 2026-10-23T19:35:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Parses `stubs` and registers each with `loader`.
pub fn register_stubs(
  context: &mut boa_engine::Context,
  loader: &crate::stub_loader::StubLoader,
  stubs: &[typewright::domain::vectors::stub_module::StubModule],
) -> std::result::Result<(), crate::harness_error::HarnessError> {
  for stub in stubs {
    let stage = std::format!("stub {}", stub.specifier);
    let module = crate::parse_module::parse_module(context, &stage, stub.source.js())?;
    loader.register(&stub.specifier, module);
  }
  std::result::Result::Ok(())
}

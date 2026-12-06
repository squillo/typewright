//! `install_host`: bind the host state into a fresh context, seeded from the session's `HostFixture`.
//!
//! Called after the world's DOM is installed, when it has one, and before any script loads. The registry comes
//! first: everything that follows records into it or hangs its interface off it.
//!
//! The window's state is installed only in a world that has a document (TW-10 E4): `localStorage` and
//! `sessionStorage` are the window's and `cookie` is the document's, so a worker's global scope has none of them.
//! Everything else is in every world: each environment's profile has the global scope (`location`), the timers and
//! the network, `publish` is the test host's own, and Trusted Types follow the fixture.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW. Storage; cookies and location follow in this file.
//! - 2026-10-24T03:45:00Z @AI(typewright-v1 P1): cookies and location installed.
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): timers installed.
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): takes the whole `HostFixture` (not only its `HostEnv`) and installs
//!   `fetch`, which answers from the fixture's scripted rows.
//! - 2026-11-08T22:41:24Z @AI(typewright-v1 A2, lane H): `publish` installed LAST (the test-host-only capability a script calls to hand a value back).
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): `trustedTypes` installed after `publish`, and only for a fixture whose document enforces Trusted Types.
//! - 2026-11-20T14:01:21Z @AI(typewright-v1 TW-10 E4, the per-environment world): takes the world's `document`, `None` in a world without the DOM; storage and cookies are installed only with one, and `location` is linked to it.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs the host state from `fixture` into a world whose document is `document` (`None` when the world has no
/// DOM): its env (storage and cookies only with a document, and location), its scripted fetch answers, the
/// test-host-only `publish` capability, and, LAST and only when the fixture enforces them, Trusted Types.
pub fn install_host(
  fixture: &typewright::domain::vectors::host::host_fixture::HostFixture,
  document: std::option::Option<&boa_engine::JsObject>,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  crate::host::registry::install(context)?;
  if let std::option::Option::Some(document) = document {
    crate::host::install_storage::install_storage(&fixture.env, context)?;
    crate::host::install_cookies::install_cookies(&fixture.env, document, context)?;
  }
  crate::host::install_location::install_location(&fixture.env, document, context)?;
  crate::host::install_timers::install_timers(context)?;
  crate::host::install_fetch::install_fetch(fixture, context)?;
  crate::host::install_publish::install_publish(context)?;
  crate::host::install_trusted_types::install_trusted_types(fixture, context)?;
  std::result::Result::Ok(())
}

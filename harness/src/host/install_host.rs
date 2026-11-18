//! `install_host`: bind the host state into a fresh context, seeded from the session's `HostFixture`.
//!
//! Called after the DOM is installed (the document exists), before any script loads. The registry comes
//! first: everything that follows records into it or hangs its interface off it.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW. Storage; cookies and location follow in this file.
//! - 2026-10-24T03:45:00Z @AI(PRD-875-EXT P1): cookies and location installed.
//! - 2026-10-24T05:00:00Z @AI(PRD-875-EXT P1): timers installed.
//! - 2026-10-24T23:20:00Z @AI(PRD-875-EXT P1): takes the whole `HostFixture` (not only its `HostEnv`) and installs
//!   `fetch`, which answers from the fixture's scripted rows.
//! - 2026-11-08T22:41:24Z @AI(PRD-875-EXT A2, lane H): `publish` installed LAST (the test-host-only capability a script calls to hand a value back).
//! - 2026-11-18T21:07:58Z @AI(PRD-875-EXT TW-11, Trusted Types, on Scott's ruling "Per-script, closure-held"): `trustedTypes` installed after `publish`, and only for a fixture whose document enforces Trusted Types.

/// Installs the host state from `fixture`: its env (storage, cookies, location), its scripted fetch answers, the
/// test-host-only `publish` capability, and, LAST and only when the document enforces them, Trusted Types.
pub fn install_host(
  fixture: &typewright::domain::vectors::host::host_fixture::HostFixture,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  crate::host::registry::install(context)?;
  crate::host::install_storage::install_storage(&fixture.env, context)?;
  crate::host::install_cookies::install_cookies(&fixture.env, context)?;
  crate::host::install_location::install_location(&fixture.env, context)?;
  crate::host::install_timers::install_timers(context)?;
  crate::host::install_fetch::install_fetch(fixture, context)?;
  crate::host::install_publish::install_publish(context)?;
  crate::host::install_trusted_types::install_trusted_types(fixture, context)?;
  std::result::Result::Ok(())
}

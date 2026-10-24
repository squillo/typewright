//! `install_host`: bind the host state into a fresh context, seeded from the session's `HostEnv`.
//!
//! Called after the DOM is installed (the document exists), before any script loads. The registry comes
//! first: everything that follows records into it or hangs its interface off it.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW. Storage; cookies and location follow in this file.
//! - 2026-10-24T03:45:00Z @AI(PRD-875-EXT P1): cookies and location installed.
//! - 2026-10-24T05:00:00Z @AI(PRD-875-EXT P1): timers installed.

/// Installs the host state from `env`.
pub fn install_host(
  env: &typewright::domain::vectors::host::host_env::HostEnv,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  crate::host::registry::install(context)?;
  crate::host::install_storage::install_storage(env, context)?;
  crate::host::install_cookies::install_cookies(env, context)?;
  crate::host::install_location::install_location(env, context)?;
  crate::host::install_timers::install_timers(context)?;
  std::result::Result::Ok(())
}

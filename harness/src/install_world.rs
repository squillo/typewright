//! `install_world`: an environment's world, installed into a fresh context (TW-10 E4).
//!
//! What the world holds is read from the environment's profile (`EnvironmentProfile`), never decided here. Where
//! the profile has the DOM (a page, a content script) the world is the one the harness has always built: the DOM,
//! then the host state with its window's storage and cookies. Where it does not (a service worker, a worker) no
//! DOM name is installed, and neither are storage and cookies: a script that names one fails as a browser fails
//! it, with a `ReferenceError`, which `outside_profile` reads as the audit's typed refusal. The host's other parts
//! are in every world (`install_host`).
//!
//! Revision History
//! - 2026-11-20T14:03:28Z @AI(typewright-v1 TW-10 E4, the per-environment world): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs `environment`'s world into `context`, its host seeded from `fixture`, and returns the world's
/// document: `Some` where the profile has the DOM, `None` where it does not.
pub fn install_world(
  environment: typewright::domain::environment::target_environment::Environment,
  fixture: &typewright::domain::vectors::host::host_fixture::HostFixture,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::option::Option<boa_engine::JsObject>> {
  if !typewright::domain::environment::environment_profile::EnvironmentProfile::of(environment)
    .has(typewright::domain::environment::capability::Capability::Dom)
  {
    crate::host::install_host::install_host(fixture, std::option::Option::None, context)?;
    return std::result::Result::Ok(std::option::Option::None);
  }
  crate::dom::install_dom::install_dom(context)?;
  let document = crate::dom::protos::entry("document", context)?;
  crate::host::install_host::install_host(fixture, std::option::Option::Some(&document), context)?;
  std::result::Result::Ok(std::option::Option::Some(document))
}

//! `run_environment_session`: run a session in the world its environment names, and refuse what is outside it
//! (TW-10 E4).
//!
//! The world holds what the environment's profile has and nothing else (`install_world`): a service worker's and a
//! worker's hold no DOM, no storage and no cookies. A script that names a name outside the profile is refused with
//! the audit's own typed refusal, at the stage it ran (`HarnessError::OutsideProfile`), not left as the engine's
//! raw `ReferenceError`. So a program is refused for its environment twice, by the same rule: before it is printed
//! (`compile_for_environment`) and when it runs here.
//!
//! Revision History
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the sibling session shape and the typed run-time refusal): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Runs `session` in its environment's world to an outcome, or says why it cannot.
///
/// ```
/// let session = typewright_boa::kit::session_builder::SessionBuilder::classic(std::vec![
///   typewright::domain::ts_module::stmt::Stmt::Expression(typewright::domain::ts_module::expr::Expr::ident(
///     typewright::domain::js_literal::js_ident::JsIdent::new("document")?,
///   )),
/// ])
/// .build()?;
/// let worker = typewright::domain::environment::target_environment::Environment::ServiceWorker;
/// let run = typewright_boa::run_environment_session::run_environment_session(
///   &typewright::domain::vectors::environment_session::EnvironmentSession { environment: worker, session },
/// );
/// std::assert_eq!(
///   run,
///   std::result::Result::Err(typewright_boa::harness_error::HarnessError::OutsideProfile {
///     stage: std::string::String::from("artifact"),
///     refusal: typewright::domain::environment::environment_refusal::EnvironmentRefusal::Global {
///       environment: worker,
///       capability: typewright::domain::environment::capability::Capability::Dom,
///       name: std::string::String::from("document"),
///     },
///   })
/// );
/// # std::result::Result::<(), std::boxed::Box<dyn std::error::Error>>::Ok(())
/// ```
pub fn run_environment_session(
  session: &typewright::domain::vectors::environment_session::EnvironmentSession,
) -> std::result::Result<
  typewright::domain::vectors::session_outcome::SessionOutcome,
  crate::harness_error::HarnessError,
> {
  crate::run_in_world::run_in_world(&session.session, session.environment)
    .map_err(|failure| crate::outside_profile::outside_profile(failure, session.environment))
}

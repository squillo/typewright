//! `InContentScript`: the place of an extension's content script: the page's DOM in an isolated world (TW-10 E3),
//! `Environment::ContentScript`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T02:17:30Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `PlaceEnvironment` (`Environment::ContentScript`) and `Distinct` from the other three place markers, appended last, so a foreign global's places can name this place (census mechanism D).
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `PlacesAdmit<T>` for every `Ambient` type, appended last: a place with the DOM admits a foreign global of any type that names no decoded record.

/// The place of an extension's content script: the page's DOM in an isolated world.
#[derive(Debug)]
pub enum InContentScript {}

impl crate::rust::place_seal::PlaceSeal for InContentScript {}

impl crate::rust::place::Place for InContentScript {}

impl crate::rust::has::Has<crate::rust::dom::Dom> for InContentScript {}

impl crate::rust::place_environment::PlaceEnvironment for InContentScript {
  const ENVIRONMENT: crate::domain::environment::target_environment::Environment =
    crate::domain::environment::target_environment::Environment::ContentScript;
}

impl crate::rust::distinct::Distinct<crate::rust::in_page::InPage> for InContentScript {}

impl crate::rust::distinct::Distinct<crate::rust::in_service_worker::InServiceWorker>
  for InContentScript
{
}

impl crate::rust::distinct::Distinct<crate::rust::in_worker::InWorker> for InContentScript {}

impl<T: crate::rust::ambient::Ambient> crate::rust::places_admit::PlacesAdmit<T>
  for InContentScript
{
}

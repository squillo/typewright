//! `InServiceWorker`: the place of an extension's service worker: the extension API and no DOM (TW-10 E3),
//! `Environment::ServiceWorker`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T02:17:30Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `PlaceEnvironment` (`Environment::ServiceWorker`) and `Distinct` from the other three place markers, appended last, so a foreign global's places can name this place (census mechanism D).
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `PlacesAdmit<T>` for every `Ambient` type that is `WithoutDom`, appended last, asked in that order: a place with no DOM admits a foreign global only of a type that names no decoded record and no DOM interface lib.webworker.d.ts lacks.

/// The place of an extension's service worker: the extension API and no DOM.
#[derive(Debug)]
pub enum InServiceWorker {}

impl crate::rust::place_seal::PlaceSeal for InServiceWorker {}

impl crate::rust::place::Place for InServiceWorker {}

impl crate::rust::place_environment::PlaceEnvironment for InServiceWorker {
  const ENVIRONMENT: crate::domain::environment::target_environment::Environment =
    crate::domain::environment::target_environment::Environment::ServiceWorker;
}

impl crate::rust::distinct::Distinct<crate::rust::in_page::InPage> for InServiceWorker {}

impl crate::rust::distinct::Distinct<crate::rust::in_content_script::InContentScript>
  for InServiceWorker
{
}

impl crate::rust::distinct::Distinct<crate::rust::in_worker::InWorker> for InServiceWorker {}

impl<T: crate::rust::ambient::Ambient + crate::rust::without_dom::WithoutDom>
  crate::rust::places_admit::PlacesAdmit<T> for InServiceWorker
{
}

//! `InServiceWorker`: the place of an extension's service worker: the extension API and no DOM (TW-10 E3),
//! `Environment::ServiceWorker`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(PRD-875-EXT TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.

/// The place of an extension's service worker: the extension API and no DOM.
#[derive(Debug)]
pub enum InServiceWorker {}

impl crate::rust::place_seal::PlaceSeal for InServiceWorker {}

impl crate::rust::place::Place for InServiceWorker {}

//! `InWorker`: the place of a plain worker global scope: no DOM (TW-10 E3), `Environment::Worker`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The place of a plain worker global scope: no DOM.
#[derive(Debug)]
pub enum InWorker {}

impl crate::rust::place_seal::PlaceSeal for InWorker {}

impl crate::rust::place::Place for InWorker {}

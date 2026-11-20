//! `InWorker`: the place of a plain worker global scope: no DOM (TW-10 E3), `Environment::Worker`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(PRD-875-EXT TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.

/// The place of a plain worker global scope: no DOM.
#[derive(Debug)]
pub enum InWorker {}

impl crate::rust::place_seal::PlaceSeal for InWorker {}

impl crate::rust::place::Place for InWorker {}

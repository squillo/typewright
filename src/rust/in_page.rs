//! `InPage`: the place of a document's own script (TW-10 E3), `Environment::Page`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(PRD-875-EXT TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.

/// The place of a document's own script.
#[derive(Debug)]
pub enum InPage {}

impl crate::rust::place_seal::PlaceSeal for InPage {}

impl crate::rust::place::Place for InPage {}

impl crate::rust::has::Has<crate::rust::dom::Dom> for InPage {}

//! `InContentScript`: the place of an extension's content script: the page's DOM in an isolated world (TW-10 E3),
//! `Environment::ContentScript`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(PRD-875-EXT TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.

/// The place of an extension's content script: the page's DOM in an isolated world.
#[derive(Debug)]
pub enum InContentScript {}

impl crate::rust::place_seal::PlaceSeal for InContentScript {}

impl crate::rust::place::Place for InContentScript {}

impl crate::rust::has::Has<crate::rust::dom::Dom> for InContentScript {}

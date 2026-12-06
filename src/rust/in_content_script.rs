//! `InContentScript`: the place of an extension's content script: the page's DOM in an isolated world (TW-10 E3),
//! `Environment::ContentScript`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The place of an extension's content script: the page's DOM in an isolated world.
#[derive(Debug)]
pub enum InContentScript {}

impl crate::rust::place_seal::PlaceSeal for InContentScript {}

impl crate::rust::place::Place for InContentScript {}

impl crate::rust::has::Has<crate::rust::dom::Dom> for InContentScript {}

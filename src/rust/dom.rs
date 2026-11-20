//! `Dom`: the DOM as a capability marker (TW-10 E3), `Capability::Dom` in the capability table.
//!
//! A page and a content script have it; a service worker and a worker do not. `Block::document`, the one road to
//! a DOM value in the typed layer, asks `Has<Dom>`.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(PRD-875-EXT TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.

/// The DOM capability.
#[derive(Debug)]
pub enum Dom {}

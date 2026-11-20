//! `Has<C>`: a place that has capability `C` (TW-10 E3).
//!
//! The typed layer's builders that read a host global ask for it in a bound, so a script built for a place that
//! lacks the capability does not compile. The implementations are the capability table's (`EnvironmentProfile`)
//! for the capabilities the typed layer gates; only this crate's places can implement it.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(PRD-875-EXT TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.

/// The place has capability `C`.
pub trait Has<C>: crate::rust::place::Place {}
